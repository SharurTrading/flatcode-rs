//! A non-unique secondary index from index keys to the primaries carrying them.

use std::collections::{HashMap, HashSet};
use std::hash::Hash;

/// Maps each primary key to one index key and each index key to its primaries.
///
/// A primary carries exactly one index key at a time; inserting it under a
/// different index key moves it, leaving no stale entry under the old key. An
/// index key whose last primary moves away or is removed stops existing, so
/// [`SecondaryIndex::index_key_count`] counts only keys with at least one
/// primary. Lookups return primaries in unspecified order.
///
/// ```
/// use app_components::secondary_index::SecondaryIndex;
/// let mut index = SecondaryIndex::new();
/// index.insert(1, "red");
/// index.insert(2, "red");
/// assert_eq!(index.lookup(&"red").len(), 2);
/// assert_eq!(index.insert(1, "blue"), Some("red"));
/// assert_eq!(index.lookup(&"red"), [&2]);
/// ```
#[derive(Debug)]
pub struct SecondaryIndex<K, I> {
    by_primary: HashMap<K, I>,
    by_index: HashMap<I, HashSet<K>>,
}

impl<K, I> Default for SecondaryIndex<K, I> {
    fn default() -> Self {
        Self {
            by_primary: HashMap::new(),
            by_index: HashMap::new(),
        }
    }
}

impl<K: Eq + Hash + Clone, I: Eq + Hash + Clone> SecondaryIndex<K, I> {
    /// Creates an empty index.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Indexes `primary` under `index_key`, returning its previous index key if any.
    ///
    /// Re-inserting under the same index key returns that key and changes nothing.
    pub fn insert(&mut self, primary: K, index_key: I) -> Option<I> {
        let previous = self.by_primary.insert(primary.clone(), index_key.clone());
        if let Some(old_key) = &previous
            && *old_key != index_key
        {
            self.detach(&primary, old_key);
        }
        self.by_index.entry(index_key).or_default().insert(primary);
        previous
    }

    /// Removes `primary`, returning the index key it carried, if it was indexed.
    pub fn remove(&mut self, primary: &K) -> Option<I> {
        let index_key = self.by_primary.remove(primary)?;
        self.detach(primary, &index_key);
        Some(index_key)
    }

    /// Returns the primaries indexed under `index_key`, in unspecified order.
    #[must_use]
    pub fn lookup(&self, index_key: &I) -> Vec<&K> {
        self.by_index
            .get(index_key)
            .map_or_default(|primaries| primaries.iter().collect())
    }

    /// Returns the index key `primary` carries, if it is indexed.
    #[must_use]
    pub fn index_key_of(&self, primary: &K) -> Option<&I> {
        self.by_primary.get(primary)
    }

    /// Returns how many primaries are indexed.
    #[must_use]
    pub fn primary_count(&self) -> usize {
        self.by_primary.len()
    }

    /// Returns how many index keys currently hold at least one primary.
    #[must_use]
    pub fn index_key_count(&self) -> usize {
        self.by_index.len()
    }

    /// Returns whether no primaries are indexed.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.by_primary.is_empty()
    }

    fn detach(&mut self, primary: &K, index_key: &I) {
        let Some(primaries) = self.by_index.get_mut(index_key) else {
            return;
        };
        primaries.remove(primary);
        if primaries.is_empty() {
            self.by_index.remove(index_key);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn insert_groups_primaries_under_each_index_key() {
        let mut index = SecondaryIndex::new();
        assert!(index.is_empty());
        assert_eq!(index.insert(1, "red"), None);
        assert_eq!(index.insert(2, "red"), None);
        assert_eq!(index.insert(3, "blue"), None);
        assert_eq!(sorted_lookup(&index, "red"), [1, 2]);
        assert_eq!(sorted_lookup(&index, "blue"), [3]);
        assert_eq!(index.index_key_of(&2), Some(&"red"));
        assert_eq!(index.primary_count(), 3);
        assert_eq!(index.index_key_count(), 2);
        assert!(!index.is_empty());
    }

    #[test]
    fn moving_a_primary_leaves_no_stale_entry() {
        let mut index = SecondaryIndex::new();
        index.insert(1, "red");
        index.insert(2, "red");
        assert_eq!(index.insert(1, "blue"), Some("red"));
        assert_eq!(sorted_lookup(&index, "red"), [2]);
        assert_eq!(sorted_lookup(&index, "blue"), [1]);
        assert_eq!(index.index_key_of(&1), Some(&"blue"));
        assert_eq!(index.primary_count(), 2);
    }

    #[test]
    fn reinserting_under_the_same_key_keeps_one_entry() {
        let mut index = SecondaryIndex::new();
        assert_eq!(index.insert(1, "red"), None);
        assert_eq!(index.insert(1, "red"), Some("red"));
        assert_eq!(sorted_lookup(&index, "red"), [1]);
        assert_eq!(index.primary_count(), 1);
        assert_eq!(index.index_key_count(), 1);
    }

    #[test]
    fn emptied_index_keys_disappear() {
        let mut index = SecondaryIndex::new();
        index.insert(1, "red");
        assert_eq!(index.insert(1, "blue"), Some("red"));
        assert_eq!(index.lookup(&"red"), Vec::<&i32>::new());
        assert_eq!(index.index_key_count(), 1);
        assert_eq!(index.remove(&1), Some("blue"));
        assert_eq!(index.index_key_count(), 0);
        assert!(index.is_empty());
    }

    #[test]
    fn remove_returns_the_key_and_forgets_the_primary() {
        let mut index = SecondaryIndex::new();
        index.insert(1, "red");
        index.insert(2, "red");
        assert_eq!(index.remove(&1), Some("red"));
        assert_eq!(index.index_key_of(&1), None);
        assert_eq!(sorted_lookup(&index, "red"), [2]);
        assert_eq!(index.primary_count(), 1);
    }

    #[test]
    fn unknown_primaries_and_keys_are_absent() {
        let mut index: SecondaryIndex<i32, &str> = SecondaryIndex::default();
        assert_eq!(index.remove(&99), None);
        assert_eq!(index.index_key_of(&99), None);
        assert_eq!(index.lookup(&"missing"), Vec::<&i32>::new());
        assert_eq!(index.primary_count(), 0);
        assert_eq!(index.index_key_count(), 0);
    }

    fn sorted_lookup(index: &SecondaryIndex<i32, &str>, key: &str) -> Vec<i32> {
        let mut primaries: Vec<i32> = index.lookup(&key).into_iter().copied().collect();
        primaries.sort_unstable();
        primaries
    }
}
