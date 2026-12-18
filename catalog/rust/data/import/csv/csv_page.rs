//! Bounded CSV page reads retaining completed records before a terminal failure.

use crate::csv_reader::{CsvReadError, CsvReader};
use std::io::BufRead;
use std::num::NonZeroUsize;

/// Page termination reason.
#[derive(Debug)]
pub enum CsvPageEnd {
    /// Page reached its record count limit; more input may remain.
    Limit,
    /// Clean end of input was observed.
    Eof,
    /// A later record failed; preceding complete records remain available.
    Failed(CsvReadError),
}

/// A page of complete records and its termination status.
#[derive(Debug)]
pub struct CsvPage {
    /// Completed records in input order.
    pub rows: Vec<Vec<Vec<u8>>>,
    /// Why the page ended.
    pub end: CsvPageEnd,
}

/// Reads at most a bounded number of records without hiding a terminal error.
pub fn csv_page(reader: &mut CsvReader<impl BufRead>, limit: NonZeroUsize) -> CsvPage {
    let mut rows = Vec::new();
    for _ in 0..limit.get() {
        match reader.read_record() {
            Ok(Some(row)) => rows.push(row),
            Ok(None) => {
                return CsvPage {
                    rows,
                    end: CsvPageEnd::Eof,
                };
            }
            Err(error) => {
                return CsvPage {
                    rows,
                    end: CsvPageEnd::Failed(error),
                };
            }
        }
    }
    CsvPage {
        rows,
        end: CsvPageEnd::Limit,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::csv_dialect::CsvDialect;
    use crate::csv_limits::CsvLimits;

    #[test]
    fn retains_completed_rows_across_page_limit_and_read_failure() {
        let limits = CsvLimits {
            record_bytes: NonZeroUsize::new(20).expect("positive fixture size"),
            field_bytes: NonZeroUsize::new(10).expect("positive fixture size"),
            fields: NonZeroUsize::new(2).expect("positive fixture size"),
        };
        let mut reader = CsvReader::new(b"a\nb\n\"bad".as_slice(), CsvDialect::default(), limits);
        let first = csv_page(&mut reader, NonZeroUsize::MIN);
        assert_eq!(first.rows, [vec![b"a".to_vec()]]);
        assert!(matches!(first.end, CsvPageEnd::Limit));
        let second = csv_page(
            &mut reader,
            NonZeroUsize::new(2).expect("positive fixture size"),
        );
        assert_eq!(second.rows, [vec![b"b".to_vec()]]);
        assert!(matches!(
            second.end,
            CsvPageEnd::Failed(CsvReadError::Syntax)
        ));
    }

    #[test]
    fn empty_reader_returns_end_of_file() {
        let limits = CsvLimits {
            record_bytes: NonZeroUsize::new(20).expect("positive fixture size"),
            field_bytes: NonZeroUsize::new(10).expect("positive fixture size"),
            fields: NonZeroUsize::new(2).expect("positive fixture size"),
        };
        let mut empty = CsvReader::new(b"".as_slice(), CsvDialect::default(), limits);
        assert!(matches!(
            csv_page(&mut empty, NonZeroUsize::MIN).end,
            CsvPageEnd::Eof
        ));
    }
}
