//! Typed export schema validation and row formatting.

use crate::format_typed_cell::{CellFormatError, format_typed_cell};
use crate::header_index::{HeaderIndex, HeaderIndexError};
use crate::parse_cell::{CellType, CellValue};

/// Column declared in the output schema.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ExportColumn {
    /// Column header.
    pub name: String,
    /// Value type.
    pub kind: CellType,
    /// Whether null cells are accepted.
    pub nullable: bool,
}

/// Invalid export schema.
#[derive(Debug, Eq, PartialEq)]
pub enum ExportSchemaError {
    /// Invalid header names.
    Header(HeaderIndexError),
    /// Decimal scale is unsupported at the specified column.
    Scale(usize),
}

/// Invalid export row.
#[derive(Debug, Eq, PartialEq)]
pub enum ExportRowError {
    /// Row shape differs from schema.
    Width {
        /// Expected number of cells.
        expected: usize,
        /// Supplied number of cells.
        actual: usize,
    },
    /// All invalid cells in column order.
    Cells(Vec<(usize, CellFormatError)>),
}

/// A validated typed output schema.
#[derive(Debug, Eq, PartialEq)]
pub struct ExportSchema {
    columns: Vec<ExportColumn>,
}

impl ExportSchema {
    /// Validates names, column types and decimal scale.
    ///
    /// # Errors
    ///
    /// Rejects empty or duplicate names, empty schema and unsupported scales.
    pub fn new(columns: &[ExportColumn]) -> Result<Self, ExportSchemaError> {
        let names: Vec<_> = columns.iter().map(|column| column.name.as_str()).collect();
        HeaderIndex::new(&names).map_err(ExportSchemaError::Header)?;
        for (index, column) in columns.iter().enumerate() {
            if matches!(column.kind, CellType::Decimal(scale) if scale > 38) {
                return Err(ExportSchemaError::Scale(index));
            }
        }
        Ok(Self {
            columns: columns.to_vec(),
        })
    }

    /// Returns output header names in declared order.
    #[must_use]
    pub fn header(&self) -> Vec<&str> {
        self.columns
            .iter()
            .map(|column| column.name.as_str())
            .collect()
    }

    /// Validates all typed cells before yielding any formatted row.
    ///
    /// # Errors
    ///
    /// Reports width mismatch or all failing cells.
    pub fn format_row(&self, row: &[CellValue]) -> Result<Vec<String>, ExportRowError> {
        if row.len() != self.columns.len() {
            return Err(ExportRowError::Width {
                expected: self.columns.len(),
                actual: row.len(),
            });
        }
        let mut values = Vec::new();
        let mut errors = Vec::new();
        for (index, (value, column)) in row.iter().zip(&self.columns).enumerate() {
            match format_typed_cell(value, column.kind, column.nullable) {
                Ok(text) => values.push(text),
                Err(error) => errors.push((index, error)),
            }
        }
        if errors.is_empty() {
            Ok(values)
        } else {
            Err(ExportRowError::Cells(errors))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn export_columns() -> [ExportColumn; 2] {
        [
            ExportColumn {
                name: "id".to_owned(),
                kind: CellType::Integer,
                nullable: false,
            },
            ExportColumn {
                name: "note".to_owned(),
                kind: CellType::Text,
                nullable: true,
            },
        ]
    }

    #[test]
    fn formats_named_columns_and_nullable_values() {
        let columns = export_columns();
        let schema = ExportSchema::new(&columns).expect("distinct nonempty column names");
        assert_eq!(schema.header(), ["id", "note"]);
        assert_eq!(
            schema.format_row(&[CellValue::Integer(3), CellValue::Null]),
            Ok(vec!["3".to_owned(), String::new()])
        );
    }

    #[test]
    fn rejects_wrong_row_width_and_reports_cell_errors() {
        let columns = export_columns();
        let schema = ExportSchema::new(&columns).expect("distinct nonempty column names");
        assert_eq!(
            schema.format_row(&[]),
            Err(ExportRowError::Width {
                expected: 2,
                actual: 0
            })
        );
        assert_eq!(
            schema.format_row(&[CellValue::Null, CellValue::Integer(2)]),
            Err(ExportRowError::Cells(vec![
                (0, CellFormatError::Missing),
                (1, CellFormatError::Type)
            ]))
        );
    }

    #[test]
    fn duplicate_column_names_are_rejected() {
        let columns = export_columns();
        assert!(matches!(
            ExportSchema::new(&[columns[0].clone(), columns[0].clone()]),
            Err(ExportSchemaError::Header(_))
        ));
    }
}
