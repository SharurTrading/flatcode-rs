//! A staged write set that rejects overlapping independent transactions.
use std::collections::BTreeMap;

/// One desired final value per modified key. `None` is a deletion.
#[derive(Debug, PartialEq, Eq)]
pub struct KeyedWriteSet<K, V> {
    changes: BTreeMap<K, Option<V>>,
}
impl<K: Ord, V> Default for KeyedWriteSet<K, V> {
    fn default() -> Self {
        Self::new()
    }
}
impl<K: Ord, V> KeyedWriteSet<K, V> {
    /// Creates an empty write set.
    #[must_use]
    pub fn new() -> Self {
        Self {
            changes: BTreeMap::new(),
        }
    }
    /// Sets the final desired state for a key.
    pub fn stage(&mut self, key: K, value: Option<V>) {
        self.changes.insert(key, value);
    }
    /// Merges an independent write set only if all modified keys are disjoint.
    /// # Errors
    /// Returns the unchanged other write set if any key overlaps.
    pub fn merge(&mut self, other: Self) -> Result<(), Self> {
        if other
            .changes
            .keys()
            .any(|key| self.changes.contains_key(key))
        {
            return Err(other);
        }
        self.changes.extend(other.changes);
        Ok(())
    }
    /// Transfers the staged changes to the caller.
    #[must_use]
    pub fn into_changes(self) -> BTreeMap<K, Option<V>> {
        self.changes
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn disjoint_sets_merge_with_deletions() {
        let mut first = KeyedWriteSet::new();
        first.stage("a", Some(1));
        let mut second = KeyedWriteSet::new();
        second.stage("b", None);
        assert_eq!(first.merge(second), Ok(()));
        assert_eq!(
            first.into_changes(),
            BTreeMap::from([("a", Some(1)), ("b", None)])
        );
    }
    #[test]
    fn overlapping_delete_rejects_entire_other_set() {
        let mut first = KeyedWriteSet::new();
        first.stage("a", Some(1));
        let mut second = KeyedWriteSet::new();
        second.stage("a", None);
        second.stage("b", Some(2));
        let rejected = first.merge(second).expect_err("overlapping changes");
        assert_eq!(
            rejected.into_changes(),
            BTreeMap::from([("a", None), ("b", Some(2))])
        );
        assert_eq!(first.into_changes(), BTreeMap::from([("a", Some(1))]));
    }
    #[test]
    fn staging_same_key_replaces_prior_state() {
        let mut writes = KeyedWriteSet::new();
        writes.stage("a", Some(1));
        writes.stage("a", None);
        assert_eq!(writes.merge(KeyedWriteSet::new()), Ok(()));
        assert_eq!(writes.into_changes(), BTreeMap::from([("a", None)]));
    }
}
