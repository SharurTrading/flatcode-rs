//! Number-preserving row conversion audit.

use crate::import_row_numbers::{NumberOverflow, import_row_numbers};
/// Conversion results retaining source record numbers.
#[derive(Debug, PartialEq, Eq)]
pub struct RowAudit<V, E> {
    /// Successfully converted records.
    pub accepted: Vec<(u64, V)>,
    /// Rejected records and their failures.
    pub rejected: Vec<(u64, E)>,
}
/// Converts each row without losing its source record number.
///
/// # Errors
/// Rejects an overflowing record number before conversion starts.
pub fn import_row_audit<T, V, E>(
    start: u64,
    rows: &[T],
    mut convert: impl FnMut(&T) -> Result<V, E>,
) -> Result<RowAudit<V, E>, NumberOverflow> {
    let numbered = import_row_numbers(start, rows)?;
    let mut audit = RowAudit {
        accepted: Vec::new(),
        rejected: Vec::new(),
    };
    for (number, row) in numbered {
        match convert(row) {
            Ok(value) => audit.accepted.push((number, value)),
            Err(error) => audit.rejected.push((number, error)),
        }
    }
    Ok(audit)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retains_rejections_between_successes() {
        assert_eq!(
            import_row_audit(20, &["1", "bad", "2"], |text| text
                .parse::<u32>()
                .map_err(|_| "invalid")),
            Ok(RowAudit {
                accepted: vec![(20, 1), (22, 2)],
                rejected: vec![(21, "invalid")]
            })
        );
    }

    #[test]
    fn rejects_number_overflow_before_conversion() {
        let mut called = false;
        let actual = import_row_audit(u64::MAX, &[1, 2], |_| {
            called = true;
            Ok::<_, ()>(1)
        });
        assert_eq!(actual, Err(NumberOverflow));
        assert!(!called);
    }

    #[test]
    fn empty_batch_has_no_results() {
        assert_eq!(
            import_row_audit(0, &[] as &[u8], |row| Ok::<_, ()>(*row)),
            Ok(RowAudit {
                accepted: vec![],
                rejected: vec![]
            })
        );
    }
}
