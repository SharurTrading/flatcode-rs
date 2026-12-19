//! Preserve valid and quarantined rows with original positions.

use std::collections::BTreeSet;
/// Partition preserving source row coordinates.
#[derive(Debug, PartialEq, Eq)]
pub struct RowQuarantine<'a, T> {
    /// Rows with no supplied diagnostic.
    pub clean: Vec<(usize, &'a T)>,
    /// Rows selected by one or more diagnostics.
    pub rejected: Vec<(usize, &'a T)>,
}
/// Partitions input by diagnostic positions, retaining each row once.
///
/// # Errors
/// Reports the first diagnostic position outside the input.
pub fn quarantined_rows<'a, T>(
    rows: &'a [T],
    positions: &[usize],
) -> Result<RowQuarantine<'a, T>, usize> {
    if let Some(&invalid) = positions.iter().find(|&&position| position >= rows.len()) {
        return Err(invalid);
    }
    let affected: BTreeSet<_> = positions.iter().copied().collect();
    let (rejected, clean) = rows
        .iter()
        .enumerate()
        .partition(|(position, _)| affected.contains(position));
    Ok(RowQuarantine { clean, rejected })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preserves_order_and_quarantines_each_row_once() {
        assert_eq!(
            quarantined_rows(&["a", "b", "c", "d"], &[3, 1, 3]),
            Ok(RowQuarantine {
                clean: vec![(0, &"a"), (2, &"c")],
                rejected: vec![(1, &"b"), (3, &"d")]
            })
        );
    }

    #[test]
    fn rejects_invalid_diagnostic_position() {
        assert_eq!(quarantined_rows(&[1], &[0, 1]), Err(1));
    }

    #[test]
    fn clean_rows_all_remain_when_no_diagnostics() {
        assert_eq!(
            quarantined_rows(&[1], &[]),
            Ok(RowQuarantine {
                clean: vec![(0, &1)],
                rejected: vec![]
            })
        );
    }
}
