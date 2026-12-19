//! Bounded history per record.

use std::collections::BTreeMap;
/// Retain the newest distinct revisions per key and list them newest first.
/// For equal revisions retain the last occurrence. A zero limit returns no groups.
#[must_use]
pub fn revision_history<'a, T, K: Ord, R: Ord>(
    rows: &'a [T],
    key: impl Fn(&'a T) -> K,
    revision: impl Fn(&'a T) -> R,
    limit: usize,
) -> BTreeMap<K, Vec<&'a T>> {
    if limit == 0 {
        return BTreeMap::new();
    }
    let mut groups = BTreeMap::<K, BTreeMap<R, &T>>::new();
    for row in rows {
        let history = groups.entry(key(row)).or_default();
        history.insert(revision(row), row);
        if history.len() > limit {
            history.pop_first();
        }
    }
    groups
        .into_iter()
        .map(|(k, items)| (k, items.into_values().rev().collect()))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retains_distinct_versions_per_key_and_replaces_equal_replays() {
        let rows = [
            (1, 2, "old"),
            (2, 1, "b"),
            (1, 3, "a"),
            (1, 1, "early"),
            (1, 2, "new"),
        ];
        assert_eq!(
            revision_history(&rows, |r| r.0, |r| r.1, 2),
            BTreeMap::from([(1, vec![&rows[2], &rows[4]]), (2, vec![&rows[1]])])
        );
    }

    #[test]
    fn zero_retention_drops_all_groups() {
        assert_eq!(revision_history(&[7], |r| *r, |r| *r, 0), BTreeMap::new());
    }
}
