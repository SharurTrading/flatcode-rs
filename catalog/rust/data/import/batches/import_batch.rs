//! Bounded typed import batches preserving successful and rejected rows.

use crate::csv_import::{CsvImport, CsvImportError, CsvRowIssue};
use crate::parse_cell::CellValue;
use std::io::BufRead;
use std::num::NonZeroUsize;

/// Why reading a batch ended.
#[derive(Debug)]
pub enum ImportBatchEnd {
    /// The requested record count was reached.
    Limit,
    /// End of input observed.
    Eof,
    /// Input stopped on a fatal read failure.
    Failed(CsvImportError),
}

/// A numbered batch of accepted rows and row-local failures.
#[derive(Debug)]
pub struct ImportBatch {
    /// Successfully parsed rows and their logical record numbers.
    pub accepted: Vec<(u64, Vec<CellValue>)>,
    /// Rejected rows and their logical record numbers.
    pub rejected: Vec<(u64, CsvRowIssue)>,
    /// Batch termination status.
    pub end: ImportBatchEnd,
}

/// Reads at most a bounded number of logical import records, collecting
/// successful rows and diagnostics without hiding a fatal source failure.
pub fn import_batch(import: &mut CsvImport<impl BufRead>, limit: NonZeroUsize) -> ImportBatch {
    let mut accepted = Vec::new();
    let mut rejected = Vec::new();
    for _ in 0..limit.get() {
        match import.next_row() {
            Ok(Some(row)) => match row.value {
                Ok(values) => accepted.push((row.number, values)),
                Err(error) => rejected.push((row.number, error)),
            },
            Ok(None) => {
                return ImportBatch {
                    accepted,
                    rejected,
                    end: ImportBatchEnd::Eof,
                };
            }
            Err(error) => {
                return ImportBatch {
                    accepted,
                    rejected,
                    end: ImportBatchEnd::Failed(error),
                };
            }
        }
    }
    ImportBatch {
        accepted,
        rejected,
        end: ImportBatchEnd::Limit,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::csv_dialect::CsvDialect;
    use crate::csv_limits::CsvLimits;
    use crate::csv_reader::CsvReader;
    use crate::header_mapping::UnknownColumns;
    use crate::import_plan::ImportColumn;
    use crate::parse_cell::CellType;

    #[test]
    fn batches_accept_valid_rows_retain_rejections_and_report_read_failure() {
        let limits = CsvLimits {
            record_bytes: NonZeroUsize::new(20).expect("positive fixture size"),
            field_bytes: NonZeroUsize::new(10).expect("positive fixture size"),
            fields: NonZeroUsize::MIN,
        };
        let reader = CsvReader::new(
            b"id\n1\nwrong\n2\n\"bad".as_slice(),
            CsvDialect::default(),
            limits,
        );
        let columns = [ImportColumn {
            name: "id".to_owned(),
            aliases: vec![],
            kind: CellType::Integer,
            nullable: false,
        }];
        let mut source = CsvImport::open(reader, &columns, UnknownColumns::Reject, false)
            .expect("header matches the requested column");
        let batch = import_batch(
            &mut source,
            NonZeroUsize::new(2).expect("positive fixture size"),
        );
        assert_eq!(batch.accepted, [(2, vec![CellValue::Integer(1)])]);
        assert_eq!(batch.rejected[0].0, 3);
        assert!(matches!(batch.end, ImportBatchEnd::Limit));
        let next = import_batch(
            &mut source,
            NonZeroUsize::new(3).expect("positive fixture size"),
        );
        assert_eq!(next.accepted, [(4, vec![CellValue::Integer(2)])]);
        assert!(matches!(next.end, ImportBatchEnd::Failed(_)));
    }
}
