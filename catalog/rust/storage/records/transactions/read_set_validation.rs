//! Detect conflicts in optimistic transactions that depend on previous reads.
use std::collections::BTreeMap;

/// Returns the first conflicting key in key order, or `None` when the
/// observations all hold. Each observation of `None` asserts absence.
#[must_use]
pub fn read_set_validation<'a, K: Ord>(
    current: &BTreeMap<K, u64>,
    reads: &'a BTreeMap<K, Option<u64>>,
) -> Option<&'a K> {
    reads
        .iter()
        .find_map(|(key, revision)| (current.get(key).copied() != *revision).then_some(key))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn unrelated_updates_do_not_conflict() {
        let current = BTreeMap::from([("a", 4), ("b", 9)]);
        assert_eq!(
            read_set_validation(&current, &BTreeMap::from([("a", Some(4)), ("c", None)])),
            None
        );
    }
    #[test]
    fn absence_observation_conflicts_with_insertion() {
        assert_eq!(
            read_set_validation(&BTreeMap::from([("a", 0)]), &BTreeMap::from([("a", None)])),
            Some(&"a")
        );
    }
    #[test]
    fn detects_deletion_and_version_change() {
        assert_eq!(
            read_set_validation(
                &BTreeMap::from([("b", 2)]),
                &BTreeMap::from([("a", Some(1)), ("b", Some(1))])
            ),
            Some(&"a")
        );
        assert_eq!(
            read_set_validation(
                &BTreeMap::from([("b", 2)]),
                &BTreeMap::from([("b", Some(1))])
            ),
            Some(&"b")
        );
    }
}
