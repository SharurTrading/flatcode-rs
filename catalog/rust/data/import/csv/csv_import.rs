//! Streaming typed CSV import with row-local diagnostics.

use crate::csv_reader::{CsvReadError, CsvReader};
use crate::header_mapping::UnknownColumns;
use crate::import_plan::{ImportColumn, ImportPlan, ImportPlanError, ImportRowError};
use crate::parse_cell::CellValue;
use crate::utf8_row::{Utf8CellError, utf8_row};
use std::io::BufRead;

/// Fatal import failure.
#[derive(Debug)]
pub enum CsvImportError {
    /// No source header record.
    MissingHeader,
    /// CSV decoding failed.
    Read(CsvReadError),
    /// The header had invalid UTF-8.
    HeaderUtf8(Vec<Utf8CellError>),
    /// The import plan could not be prepared.
    Plan(ImportPlanError),
    /// Logical row number exhausted.
    RowExhausted,
}

/// Row-local issue that allows subsequent CSV records to be processed.
#[derive(Debug, Eq, PartialEq)]
pub enum CsvRowIssue {
    /// Invalid UTF-8 fields.
    Utf8(Vec<Utf8CellError>),
    /// Shape or typed conversion errors.
    Typed(ImportRowError),
}

/// A logical input record with its conversion result.
#[derive(Debug, Eq, PartialEq)]
pub struct ImportedRow {
    /// One-based logical record number, counting the header as one.
    pub number: u64,
    /// Typed row or collected row errors.
    pub value: Result<Vec<CellValue>, CsvRowIssue>,
}

/// Streaming typed import after consuming and validating its header.
#[derive(Debug)]
pub struct CsvImport<R> {
    reader: CsvReader<R>,
    plan: ImportPlan,
    number: Option<u64>,
}

impl<R: BufRead> CsvImport<R> {
    /// Consumes the first logical record as the header and creates a typed plan.
    /// Optionally removes a UTF-8 BOM from the first header field.
    ///
    /// # Errors
    ///
    /// Reports missing/malformed headers and plan failures.
    pub fn open(
        mut reader: CsvReader<R>,
        columns: &[ImportColumn],
        unknown: UnknownColumns,
        strip_bom: bool,
    ) -> Result<Self, CsvImportError> {
        let header = reader
            .read_record()
            .map_err(CsvImportError::Read)?
            .ok_or(CsvImportError::MissingHeader)?;
        let mut headers = utf8_row(&header).map_err(CsvImportError::HeaderUtf8)?;
        if strip_bom && let Some(first) = headers.first_mut() {
            *first = first.strip_prefix('\u{feff}').unwrap_or(first);
        }
        let plan = ImportPlan::new(&headers, columns, unknown).map_err(CsvImportError::Plan)?;
        Ok(Self {
            reader,
            plan,
            number: Some(1),
        })
    }

    /// Reads and converts the next logical data row.
    ///
    /// # Errors
    ///
    /// Reports fatal CSV decoding or row counter failures. Invalid UTF-8,
    /// shape and typed cells are captured within the numbered row result.
    pub fn next_row(&mut self) -> Result<Option<ImportedRow>, CsvImportError> {
        let previous = self.number.ok_or(CsvImportError::RowExhausted)?;
        let Some(row) = self.reader.read_record().map_err(CsvImportError::Read)? else {
            return Ok(None);
        };
        self.number = previous.checked_add(1);
        let number = self.number.ok_or(CsvImportError::RowExhausted)?;
        let value = utf8_row(&row)
            .map_err(CsvRowIssue::Utf8)
            .and_then(|fields| self.plan.parse_row(&fields).map_err(CsvRowIssue::Typed));
        Ok(Some(ImportedRow { number, value }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::csv_dialect::CsvDialect;
    use crate::csv_limits::CsvLimits;
    use crate::parse_cell::CellType;
    use std::num::NonZeroUsize;

    #[test]
    fn continues_after_invalid_typed_row_and_stops_on_read_error() {
        let limits = CsvLimits {
            record_bytes: NonZeroUsize::new(50).expect("positive fixture size"),
            field_bytes: NonZeroUsize::new(20).expect("positive fixture size"),
            fields: NonZeroUsize::new(2).expect("positive fixture size"),
        };
        let source = b"\xef\xbb\xbfid\n1\nbad\n2\n\"broken";
        let columns = [ImportColumn {
            name: "id".to_owned(),
            aliases: vec![],
            kind: CellType::Unsigned,
            nullable: false,
        }];
        let mut import = CsvImport::open(
            CsvReader::new(source.as_slice(), CsvDialect::default(), limits),
            &columns,
            UnknownColumns::Reject,
            true,
        )
        .expect("header matches the import columns");
        assert_eq!(
            import.next_row().expect("row is syntactically valid"),
            Some(ImportedRow {
                number: 2,
                value: Ok(vec![CellValue::Unsigned(1)])
            })
        );
        assert!(matches!(
            import.next_row().expect("row is syntactically valid"),
            Some(ImportedRow {
                number: 3,
                value: Err(CsvRowIssue::Typed(_))
            })
        ));
        assert_eq!(
            import
                .next_row()
                .expect("third row is syntactically valid")
                .expect("third row exists")
                .number,
            4
        );
        assert!(matches!(import.next_row(), Err(CsvImportError::Read(_))));
    }

    #[test]
    fn empty_input_is_missing_its_header() {
        let limits = CsvLimits {
            record_bytes: NonZeroUsize::new(50).expect("positive fixture size"),
            field_bytes: NonZeroUsize::new(20).expect("positive fixture size"),
            fields: NonZeroUsize::new(2).expect("positive fixture size"),
        };
        let columns = [ImportColumn {
            name: "id".to_owned(),
            aliases: vec![],
            kind: CellType::Unsigned,
            nullable: false,
        }];
        assert!(matches!(
            CsvImport::open(
                CsvReader::new(b"".as_slice(), CsvDialect::default(), limits),
                &columns,
                UnknownColumns::Reject,
                true
            ),
            Err(CsvImportError::MissingHeader)
        ));
    }
}
