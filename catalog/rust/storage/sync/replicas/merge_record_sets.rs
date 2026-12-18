//! Three-way reconciliation of complete maps, including independent deletions.

use crate::three_way_merge::{ThreeWayMerge, three_way_merge};
use std::collections::{BTreeMap, BTreeSet};

/// Reconciled records and unresolved per-key edits.
#[derive(Debug, Eq, PartialEq)]
pub struct RecordMerge<'a, K, T> {
    /// Resolved existing keys. Resolved deletions are absent.
    pub records: BTreeMap<&'a K, &'a T>,
    /// Conflicting keys, omitted from resolved records.
    pub conflicts: BTreeMap<&'a K, (Option<&'a T>, Option<&'a T>)>,
}

/// Merges the union of all keys against a common base snapshot.
#[must_use]
pub fn merge_record_sets<'a, K: Ord, T: Eq>(
    base: &'a BTreeMap<K, T>,
    local: &'a BTreeMap<K, T>,
    remote: &'a BTreeMap<K, T>,
) -> RecordMerge<'a, K, T> {
    let keys: BTreeSet<_> = base
        .keys()
        .chain(local.keys())
        .chain(remote.keys())
        .collect();
    let mut result = RecordMerge {
        records: BTreeMap::new(),
        conflicts: BTreeMap::new(),
    };
    for key in keys {
        match three_way_merge(&base.get(key), local.get(key), remote.get(key)) {
            ThreeWayMerge::Resolved(Some(value)) => {
                result.records.insert(key, value);
            }
            ThreeWayMerge::Resolved(None) => (),
            ThreeWayMerge::Conflict { local, remote } => {
                result.conflicts.insert(key, (local, remote));
            }
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn merges_independent_changes_and_reports_delete_update_conflicts() {
        let base = BTreeMap::from([("a", 1), ("b", 1), ("c", 1)]);
        let local = BTreeMap::from([("a", 2), ("d", 4)]);
        let remote = BTreeMap::from([("a", 1), ("b", 3), ("c", 1), ("e", 5)]);
        let merged = merge_record_sets(&base, &local, &remote);
        assert_eq!(
            merged.records,
            BTreeMap::from([(&"a", &2), (&"d", &4), (&"e", &5)])
        );
        assert_eq!(merged.conflicts, BTreeMap::from([(&"b", (None, Some(&3)))]));
        assert!(merge_record_sets(&base, &base, &base).conflicts.is_empty());
        let empty = BTreeMap::<&str, i32>::new();
        assert!(merge_record_sets(&empty, &empty, &empty).records.is_empty());
    }
}
