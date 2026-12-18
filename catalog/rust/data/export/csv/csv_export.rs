//! Streaming typed CSV export with exact partial-progress reporting.

use crate::csv_writer::{CsvWriteError, CsvWriter};
use crate::export_schema::{ExportRowError, ExportSchema};
use crate::parse_cell::CellValue;
use std::io::Write;

/// Export failure including the count of completed data record writes.
#[derive(Debug)]
pub struct CsvExportFailure {
    /// Data records fully written before the error, excluding the header.
    pub completed: usize,
    /// Cause of failure.
    pub cause: CsvExportError,
}

/// Export failure classification.
#[derive(Debug)]
pub enum CsvExportError {
    /// Header write failed.
    Header(CsvWriteError),
    /// A typed data record failed schema validation.
    Row(ExportRowError),
    /// A data record write failed.
    Write(CsvWriteError),
    /// Record count overflowed.
    Count,
    /// Final flush failed.
    Flush(CsvWriteError),
}

/// Writes the schema header and typed rows in order, then flushes output.
///
/// # Errors
///
/// Returns the number of data record writes completed before the failure.
/// A write may fail partially; caller owns output rollback or recovery.
pub fn csv_export<'a>(
    writer: &mut CsvWriter<impl Write>,
    schema: &ExportSchema,
    rows: impl IntoIterator<Item = &'a [CellValue]>,
) -> Result<usize, CsvExportFailure> {
    writer
        .write_record(&schema.header())
        .map_err(|error| CsvExportFailure {
            completed: 0,
            cause: CsvExportError::Header(error),
        })?;
    let mut completed = 0_usize;
    for row in rows {
        let next = completed.checked_add(1).ok_or(CsvExportFailure {
            completed,
            cause: CsvExportError::Count,
        })?;
        let fields = schema.format_row(row).map_err(|error| CsvExportFailure {
            completed,
            cause: CsvExportError::Row(error),
        })?;
        writer
            .write_record(&fields)
            .map_err(|error| CsvExportFailure {
                completed,
                cause: CsvExportError::Write(error),
            })?;
        completed = next;
    }
    writer.flush().map_err(|error| CsvExportFailure {
        completed,
        cause: CsvExportError::Flush(error),
    })?;
    Ok(completed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::csv_dialect::CsvDialect;
    use crate::csv_limits::CsvLimits;
    use crate::export_schema::ExportColumn;
    use crate::parse_cell::CellType;
    use std::num::NonZeroUsize;

    #[test]
    fn invalid_row_reports_completed_count_and_preserves_written_rows() {
        let schema = ExportSchema::new(&[ExportColumn {
            name: "id".to_owned(),
            kind: CellType::Integer,
            nullable: false,
        }])
        .expect("schema has one valid column");
        let limits = CsvLimits {
            record_bytes: NonZeroUsize::new(20).expect("positive fixture size"),
            field_bytes: NonZeroUsize::new(10).expect("positive fixture size"),
            fields: NonZeroUsize::MIN,
        };
        let mut writer = CsvWriter::new(Vec::new(), CsvDialect::default(), limits);
        let rows = [[CellValue::Integer(1)], [CellValue::Null]];
        let error = csv_export(&mut writer, &schema, rows.iter().map(<[_; 1]>::as_slice))
            .expect_err("second row has a null required cell");
        assert_eq!(error.completed, 1);
        assert!(matches!(error.cause, CsvExportError::Row(_)));
        assert_eq!(writer.into_inner(), b"id\r\n1\r\n");
    }

    #[test]
    fn exports_header_and_valid_row() {
        let schema = ExportSchema::new(&[ExportColumn {
            name: "id".to_owned(),
            kind: CellType::Integer,
            nullable: false,
        }])
        .expect("schema has one valid column");
        let limits = CsvLimits {
            record_bytes: NonZeroUsize::new(20).expect("positive fixture size"),
            field_bytes: NonZeroUsize::new(10).expect("positive fixture size"),
            fields: NonZeroUsize::MIN,
        };
        let mut writer = CsvWriter::new(Vec::new(), CsvDialect::default(), limits);
        assert_eq!(
            csv_export(&mut writer, &schema, [&[CellValue::Integer(2)][..]])
                .expect("valid integer row fits within limits"),
            1
        );
        assert_eq!(writer.into_inner(), b"id\r\n2\r\n");
    }

    #[test]
    fn empty_export_writes_only_the_header() {
        let schema = ExportSchema::new(&[ExportColumn {
            name: "id".to_owned(),
            kind: CellType::Integer,
            nullable: false,
        }])
        .expect("schema has one valid column");
        let limits = CsvLimits {
            record_bytes: NonZeroUsize::new(20).expect("positive fixture size"),
            field_bytes: NonZeroUsize::new(10).expect("positive fixture size"),
            fields: NonZeroUsize::MIN,
        };
        let mut writer = CsvWriter::new(Vec::new(), CsvDialect::default(), limits);
        assert_eq!(
            csv_export(&mut writer, &schema, []).expect("header fits within limits"),
            0
        );
        assert_eq!(writer.into_inner(), b"id\r\n");
    }
}
