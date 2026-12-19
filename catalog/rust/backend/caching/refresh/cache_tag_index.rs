//! Cache dependency tags independent of cached value representation.
use std::collections::{BTreeMap, BTreeSet};

/// Tracks exact dependencies for each cache key.
/// Keys are returned in order when a tag invalidates them.
#[derive(Debug)]
pub struct CacheTagIndex<K, T> {
    tags: BTreeMap<K, BTreeSet<T>>,
}
impl<K: Ord, T: Ord> Default for CacheTagIndex<K, T> {
    fn default() -> Self {
        Self::new()
    }
}
impl<K: Ord, T: Ord> CacheTagIndex<K, T> {
    /// Creates an empty index.
    #[must_use]
    pub fn new() -> Self {
        Self {
            tags: BTreeMap::new(),
        }
    }
    /// Replaces all tags for a key.
    pub fn bind(&mut self, key: K, tags: BTreeSet<T>) {
        self.tags.insert(key, tags);
    }
    /// Removes a key that was evicted independently.
    pub fn remove(&mut self, key: &K) {
        self.tags.remove(key);
    }
    /// Removes and returns keys that depend on this tag. Each is returned once.
    pub fn invalidate(&mut self, tag: &T) -> Vec<K> {
        self.tags
            .extract_if(.., |_, tags| tags.contains(tag))
            .map(|(key, _)| key)
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn invalidation_removes_all_views_and_their_other_tags() {
        let mut index = CacheTagIndex::new();
        index.bind("a", BTreeSet::from(["item", "list"]));
        index.bind("b", BTreeSet::from(["item"]));
        assert_eq!(index.invalidate(&"item"), vec!["a", "b"]);
        assert_eq!(index.invalidate(&"list"), Vec::<&str>::new());
    }
    #[test]
    fn rebinding_replaces_old_dependencies() {
        let mut index = CacheTagIndex::new();
        index.bind("a", BTreeSet::from(["old"]));
        index.bind("a", BTreeSet::from(["new"]));
        assert_eq!(index.invalidate(&"old"), Vec::<&str>::new());
        assert_eq!(index.invalidate(&"new"), vec!["a"]);
    }
    #[test]
    fn independent_eviction_and_unknown_tag_are_harmless() {
        let mut index = CacheTagIndex::new();
        index.bind("a", BTreeSet::from(["item"]));
        index.remove(&"a");
        assert_eq!(index.invalidate(&"item"), Vec::<&str>::new());
        assert_eq!(index.invalidate(&"unknown"), Vec::<&str>::new());
    }
}
