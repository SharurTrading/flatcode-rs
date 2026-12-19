//! Cardinality preflight for an equality join.

use std::collections::BTreeMap;

/// Match count cannot be represented.
#[derive(Debug, PartialEq, Eq)]
pub struct FanoutOverflow;

/// Counts matched output pairs per distinct left key.
///
/// # Errors
/// Reports integer overflow while accumulating cardinality.
pub fn join_fanout<L, R, K: Ord>(
    left: &[L],
    right: &[R],
    mut left_key: impl FnMut(&L) -> K,
    mut right_key: impl FnMut(&R) -> K,
) -> Result<BTreeMap<K, u128>, FanoutOverflow> {
    let mut right_counts = BTreeMap::<K, u128>::new();
    for row in right {
        let count = right_counts.entry(right_key(row)).or_default();
        *count = count.checked_add(1).ok_or(FanoutOverflow)?;
    }
    let mut fanout = BTreeMap::<K, u128>::new();
    for row in left {
        let key = left_key(row);
        let pairs = right_counts.get(&key).copied().unwrap_or(0);
        let total = fanout.entry(key).or_default();
        *total = total.checked_add(pairs).ok_or(FanoutOverflow)?;
    }
    Ok(fanout)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn multiplies_repeated_match_counts() {
        assert_eq!(
            join_fanout(&[1, 1, 2, 3], &[1, 1, 1, 3, 4], |r| *r, |r| *r),
            Ok(BTreeMap::from([(1, 6), (2, 0), (3, 1)]))
        );
    }

    #[test]
    fn includes_zero_when_reference_is_empty() {
        assert_eq!(
            join_fanout(&[1, 1], &[] as &[u8], |r| *r, |r| *r),
            Ok(BTreeMap::from([(1, 0)]))
        );
    }

    #[test]
    fn excludes_reference_only_keys() {
        assert_eq!(
            join_fanout(&[] as &[u8], &[1], |r| *r, |r| *r),
            Ok(BTreeMap::new())
        );
    }
}
