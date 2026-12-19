//! Primary records with transactional unique alias changes.
use crate::unique_claims::UniqueClaims;
use std::collections::{BTreeMap, BTreeSet};

/// A single-owner primary record store with unique secondary aliases.
#[derive(Debug)]
pub struct IndexedRecordStore<K, A, V> {
    records: BTreeMap<K, V>,
    aliases: UniqueClaims<A, K>,
}
impl<K: Ord + Clone, A: Ord, V> Default for IndexedRecordStore<K, A, V> {
    fn default() -> Self {
        Self::new()
    }
}
impl<K: Ord + Clone, A: Ord, V> IndexedRecordStore<K, A, V> {
    /// Creates an empty store.
    #[must_use]
    pub fn new() -> Self {
        Self {
            records: BTreeMap::new(),
            aliases: UniqueClaims::new(),
        }
    }
    /// Creates or replaces a record with its complete alias set.
    /// # Errors
    /// Returns all inputs if another record owns an alias.
    pub fn put(
        &mut self,
        key: K,
        value: V,
        aliases: BTreeSet<A>,
    ) -> Result<Option<V>, (K, V, BTreeSet<A>)> {
        if let Err(rejected) = self.aliases.replace(&key, aliases) {
            return Err((key, value, rejected));
        }
        Ok(self.records.insert(key, value))
    }
    /// Resolves the current record by alias.
    #[must_use]
    pub fn get_by_alias(&self, alias: &A) -> Option<&V> {
        self.records.get(self.aliases.owner(alias)?)
    }
    /// Removes the record and releases every associated alias.
    pub fn remove(&mut self, key: &K) -> Option<V> {
        self.aliases.replace(key, BTreeSet::new()).ok()?;
        self.records.remove(key)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn replacement_updates_lookup_and_releases_old_aliases() {
        let mut store = IndexedRecordStore::new();
        assert_eq!(store.put(1, 10, BTreeSet::from(["a"])), Ok(None));
        assert_eq!(store.put(1, 20, BTreeSet::from(["b"])), Ok(Some(10)));
        assert_eq!(store.get_by_alias(&"a"), None);
        assert_eq!(store.get_by_alias(&"b"), Some(&20));
    }
    #[test]
    fn rejected_replacement_preserves_old_value_and_aliases() {
        let mut store = IndexedRecordStore::new();
        assert_eq!(store.put(1, 10, BTreeSet::from(["a"])), Ok(None));
        assert_eq!(store.put(2, 20, BTreeSet::from(["b"])), Ok(None));
        assert_eq!(
            store.put(1, 30, BTreeSet::from(["b"])),
            Err((1, 30, BTreeSet::from(["b"])))
        );
        assert_eq!(store.get_by_alias(&"a"), Some(&10));
        assert_eq!(store.get_by_alias(&"b"), Some(&20));
    }
    #[test]
    fn removing_record_releases_alias_for_reuse() {
        let mut store = IndexedRecordStore::new();
        assert_eq!(store.put(1, 10, BTreeSet::from(["a"])), Ok(None));
        assert_eq!(store.remove(&1), Some(10));
        assert_eq!(store.remove(&1), None);
        assert_eq!(store.put(2, 20, BTreeSet::from(["a"])), Ok(None));
        assert_eq!(store.get_by_alias(&"a"), Some(&20));
    }
}
