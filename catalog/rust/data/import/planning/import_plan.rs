//! Prepared typed import with exact header mapping and per-column diagnostics.

use crate::header_index::{HeaderIndex, HeaderIndexError};
use crate::header_mapping::{HeaderMapping, HeaderMappingError, HeaderRequest, UnknownColumns};
use crate::parse_cell::{CellError, CellType, CellValue, parse_cell};

/// Typed destination column.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ImportColumn {
    /// Canonical name.
    pub name: String,
    /// Additional accepted input names.
    pub aliases: Vec<String>,
    /// Conversion type.
    pub kind: CellType,
    /// Whether absence and blank input are accepted.
    pub nullable: bool,
}

/// Failure to compile a plan.
#[derive(Debug, Eq, PartialEq)]
pub enum ImportPlanError {
    /// Invalid source header.
    Header(HeaderIndexError),
    /// Invalid mapping between source and destination.
    Mapping(HeaderMappingError),
    /// Unsupported decimal scale at output column index.
    Scale(usize),
}

/// One cell conversion issue.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ImportCellIssue {
    /// Zero-based output column.
    pub column: usize,
    /// Conversion failure.
    pub error: CellError,
}

/// Invalid data row under an import plan.
#[derive(Debug, Eq, PartialEq)]
pub enum ImportRowError {
    /// Row shape differed from source header.
    Shape(HeaderMappingError),
    /// One or more cells failed conversion.
    Cells(Vec<ImportCellIssue>),
}

/// A validated mapping and typed destination schema.
#[derive(Debug, Eq, PartialEq)]
pub struct ImportPlan {
    mapping: HeaderMapping,
    columns: Vec<ImportColumn>,
}

impl ImportPlan {
    /// Compiles a mapping from source header to a typed schema.
    ///
    /// # Errors
    ///
    /// Rejects invalid headers, ambiguous mapping and unsupported decimal scales.
    pub fn new(
        headers: &[&str],
        columns: &[ImportColumn],
        unknown: UnknownColumns,
    ) -> Result<Self, ImportPlanError> {
        let index = HeaderIndex::new(headers).map_err(ImportPlanError::Header)?;
        let aliases: Vec<Vec<_>> = columns
            .iter()
            .map(|column| column.aliases.iter().map(String::as_str).collect())
            .collect();
        let mut requests = Vec::new();
        for (position, (column, aliases)) in columns.iter().zip(&aliases).enumerate() {
            if matches!(column.kind, CellType::Decimal(scale) if scale > 38) {
                return Err(ImportPlanError::Scale(position));
            }
            requests.push(HeaderRequest {
                name: &column.name,
                aliases,
                required: !column.nullable,
            });
        }
        let mapping =
            HeaderMapping::new(&index, &requests, unknown).map_err(ImportPlanError::Mapping)?;
        Ok(Self {
            mapping,
            columns: columns.to_vec(),
        })
    }

    /// Converts a complete input row to typed values in destination order.
    ///
    /// # Errors
    ///
    /// Rejects width mismatch or reports all failing cells in destination order.
    pub fn parse_row(&self, row: &[&str]) -> Result<Vec<CellValue>, ImportRowError> {
        let projected = self.mapping.project(row).map_err(ImportRowError::Shape)?;
        let mut values = Vec::new();
        let mut errors = Vec::new();
        for (index, (input, column)) in projected.into_iter().zip(&self.columns).enumerate() {
            match parse_cell(input.copied(), column.kind, column.nullable) {
                Ok(value) => values.push(value),
                Err(error) => errors.push(ImportCellIssue {
                    column: index,
                    error,
                }),
            }
        }
        if errors.is_empty() {
            Ok(values)
        } else {
            Err(ImportRowError::Cells(errors))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn import_columns() -> [ImportColumn; 3] {
        [
            ImportColumn {
                name: "id".to_owned(),
                aliases: vec!["identifier".to_owned()],
                kind: CellType::Unsigned,
                nullable: false,
            },
            ImportColumn {
                name: "active".to_owned(),
                aliases: vec![],
                kind: CellType::Boolean,
                nullable: false,
            },
            ImportColumn {
                name: "note".to_owned(),
                aliases: vec![],
                kind: CellType::Text,
                nullable: true,
            },
        ]
    }

    #[test]
    fn projects_typed_cells_and_supplies_optional_nulls() {
        let columns = import_columns();
        let plan = ImportPlan::new(&["active", "identifier"], &columns, UnknownColumns::Reject)
            .expect("headers map to the requested columns");
        assert_eq!(
            plan.parse_row(&["true", "7"]),
            Ok(vec![
                CellValue::Unsigned(7),
                CellValue::Boolean(true),
                CellValue::Null
            ])
        );
    }

    #[test]
    fn reports_cell_errors_and_wrong_row_shape() {
        let columns = import_columns();
        let plan = ImportPlan::new(&["active", "identifier"], &columns, UnknownColumns::Reject)
            .expect("headers map to the requested columns");
        assert_eq!(
            plan.parse_row(&["bad", "-1"]),
            Err(ImportRowError::Cells(vec![
                ImportCellIssue {
                    column: 0,
                    error: CellError::Integer
                },
                ImportCellIssue {
                    column: 1,
                    error: CellError::Boolean
                },
            ]))
        );
        assert!(matches!(
            plan.parse_row(&["true"]),
            Err(ImportRowError::Shape(_))
        ));
    }

    #[test]
    fn rejects_missing_required_header() {
        let columns = import_columns();
        assert!(matches!(
            ImportPlan::new(&["active"], &columns, UnknownColumns::Ignore),
            Err(ImportPlanError::Mapping(_))
        ));
    }
}
