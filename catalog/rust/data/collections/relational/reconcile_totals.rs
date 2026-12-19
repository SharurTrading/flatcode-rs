//! Compare unsigned grouped totals across two sources.

use crate::group_reductions::group_reductions;
use std::collections::BTreeMap;

/// Optional aggregate on each side of a discrepancy.
pub type TotalsPair = (Option<u64>, Option<u64>);
/// Identifies a source whose aggregate exceeds the supported range.
#[derive(Debug, PartialEq, Eq)]
pub enum TotalsError {
    /// Left row contributing to overflow.
    Left(usize),
    /// Right row contributing to overflow.
    Right(usize),
}

/// Compares aggregate amounts, returning only discrepancies.
///
/// # Errors
/// Reports the original contributing row of an overflowing group.
pub fn reconcile_totals<L, R, K: Ord + Clone>(
    left: &[L],
    right: &[R],
    mut left_entry: impl FnMut(&L) -> (K, u64),
    mut right_entry: impl FnMut(&R) -> (K, u64),
) -> Result<BTreeMap<K, TotalsPair>, TotalsError> {
    let left_rows: Vec<_> = left.iter().map(&mut left_entry).collect();
    let right_rows: Vec<_> = right.iter().map(&mut right_entry).collect();
    let fold = |sum: &mut u64, row: &(K, u64)| {
        *sum = sum.checked_add(row.1).ok_or(())?;
        Ok::<(), ()>(())
    };
    let left_totals = group_reductions(&left_rows, |pair| pair.0.clone(), || 0_u64, fold)
        .map_err(|failure| TotalsError::Left(failure.position))?;
    let mut right_totals = group_reductions(&right_rows, |pair| pair.0.clone(), || 0_u64, fold)
        .map_err(|failure| TotalsError::Right(failure.position))?;
    let mut discrepancies = BTreeMap::new();
    for (key, total) in left_totals {
        let other = right_totals.remove(&key);
        if other != Some(total) {
            discrepancies.insert(key, (Some(total), other));
        }
    }
    discrepancies.extend(
        right_totals
            .into_iter()
            .map(|(key, total)| (key, (None, Some(total)))),
    );
    Ok(discrepancies)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sums_before_comparing_and_keeps_one_sided_keys() {
        let left = [("a", 1), ("a", 2), ("b", 0), ("c", 7)];
        let right = [("a", 3), ("c", 8), ("d", 0)];
        assert_eq!(
            reconcile_totals(&left, &right, |r| *r, |r| *r),
            Ok(BTreeMap::from([
                ("b", (Some(0), None)),
                ("c", (Some(7), Some(8))),
                ("d", (None, Some(0)))
            ]))
        );
    }

    #[test]
    fn overflow_is_reported_in_source_coordinates() {
        assert_eq!(
            reconcile_totals(&[(0, 1)], &[(1, u64::MAX), (2, 3), (1, 1)], |r| *r, |r| *r),
            Err(TotalsError::Right(2))
        );
    }

    #[test]
    fn identical_empty_sources_have_no_discrepancies() {
        assert_eq!(
            reconcile_totals(&[] as &[(u8, u64)], &[], |r| *r, |r: &(u8, u64)| *r),
            Ok(BTreeMap::new())
        );
    }
}
