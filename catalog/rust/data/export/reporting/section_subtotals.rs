//! Subtotal a grouped report using validated section ranges.

use crate::report_sections::report_sections;
/// Invalid section or overflowing subtotal.
#[derive(Debug, PartialEq, Eq)]
pub enum SubtotalError {
    /// Reopened group at an original row position.
    Reopened(usize),
    /// Subtotal overflow or invalid section range.
    Overflow,
}
/// Returns subtotals in report order.
///
/// # Errors
/// Rejects reopened groups and unrepresentable subtotals.
pub fn section_subtotals<T, K: Ord + Clone>(
    rows: &[T],
    key: impl FnMut(&T) -> K,
    mut value: impl FnMut(&T) -> u64,
) -> Result<Vec<(K, u64)>, SubtotalError> {
    report_sections(rows, key)
        .map_err(SubtotalError::Reopened)?
        .into_iter()
        .map(|(group, range)| {
            let section = rows.get(range).ok_or(SubtotalError::Overflow)?;
            let subtotal = section.iter().try_fold(0_u64, |sum, row| {
                sum.checked_add(value(row)).ok_or(SubtotalError::Overflow)
            })?;
            Ok((group, subtotal))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sums_each_section_in_original_order() {
        assert_eq!(
            section_subtotals(&[("b", 1), ("b", 2), ("a", 4)], |r| r.0, |r| r.1),
            Ok(vec![("b", 3), ("a", 4)])
        );
    }

    #[test]
    fn detects_reopened_section_before_value_evaluation() {
        let mut called = false;
        let result = section_subtotals(
            &[1, 2, 1],
            |r| *r,
            |_| {
                called = true;
                1
            },
        );
        assert_eq!(result, Err(SubtotalError::Reopened(2)));
        assert!(!called);
    }

    #[test]
    fn rejects_subtotal_overflow() {
        assert_eq!(
            section_subtotals(&[(1, u64::MAX), (1, 1)], |r| r.0, |r| r.1),
            Err(SubtotalError::Overflow)
        );
    }
}
