//! Bounded least-recently-used cache for small in-memory collections.

use std::borrow::Borrow;
use std::collections::VecDeque;
use std::fmt;

/// A cache must have positive capacity.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ZeroCapacity;

impl fmt::Display for ZeroCapacity {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("cache capacity must be positive")
    }
}

impl std::error::Error for ZeroCapacity {}

/// The result of inserting a key and value into the cache.
#[derive(Debug, PartialEq, Eq)]
pub enum InsertOutcome<K, V> {
    /// A new entry filled an available slot.
    Inserted,
    /// The previous value for an existing key was replaced.
    Replaced(V),
    /// The least-recently-used entry was evicted to make room for a new key.
    Evicted(K, V),
}

/// An item-bounded cache whose entries are ordered by recency.
///
/// Successful lookups and insertions promote entries. Misses do not change
/// recency. Keys must obey their `Eq` and `Borrow` contracts. Linear-time
/// lookup and removal keep the implementation compact for small caches.
/// The limit is the number of entries and storage uses standard collection
/// allocation behavior.
///
/// ```
/// use app_components::lru_cache::{InsertOutcome, LruCache};
/// let mut cache = LruCache::new(2)?;
/// assert_eq!(cache.insert("a", 1), InsertOutcome::Inserted);
/// assert_eq!(cache.insert("b", 2), InsertOutcome::Inserted);
/// assert_eq!(cache.get(&"a"), Some(&1));
/// assert_eq!(cache.insert("c", 3), InsertOutcome::Evicted("b", 2));
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug)]
pub struct LruCache<K, V> {
    capacity: usize,
    entries: VecDeque<(K, V)>,
}

impl<K: Eq, V> LruCache<K, V> {
    /// Creates an empty cache with a positive entry limit.
    ///
    /// # Errors
    /// Returns an error if capacity is zero.
    pub fn new(capacity: usize) -> Result<Self, ZeroCapacity> {
        if capacity == 0 {
            return Err(ZeroCapacity);
        }
        Ok(Self {
            capacity,
            entries: VecDeque::new(),
        })
    }

    /// Looks up a key, making a matching entry the most recent one.
    pub fn get<Q: Eq + ?Sized>(&mut self, key: &Q) -> Option<&V>
    where
        K: Borrow<Q>,
    {
        let entry = self.remove_entry(key)?;
        self.entries.push_back(entry);
        self.entries.back().map(|(_, value)| value)
    }

    /// Inserts or updates a key, making it the most recent entry.
    ///
    /// An update retains the original key and returns its previous value.
    /// A new entry evicts the least-recently-used one only at capacity.
    pub fn insert(&mut self, key: K, value: V) -> InsertOutcome<K, V> {
        if let Some((stored_key, previous)) = self.remove_entry(&key) {
            self.entries.push_back((stored_key, value));
            return InsertOutcome::Replaced(previous);
        }
        let evicted = if self.entries.len() == self.capacity {
            self.entries.pop_front()
        } else {
            None
        };
        self.entries.push_back((key, value));
        match evicted {
            Some((key, value)) => InsertOutcome::Evicted(key, value),
            None => InsertOutcome::Inserted,
        }
    }

    /// Removes a key and returns its value if present.
    pub fn remove<Q: Eq + ?Sized>(&mut self, key: &Q) -> Option<V>
    where
        K: Borrow<Q>,
    {
        self.remove_entry(key).map(|(_, value)| value)
    }

    /// Returns the number of cached entries.
    #[must_use]
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Returns whether the cache contains no entries.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    fn remove_entry<Q: Eq + ?Sized>(&mut self, key: &Q) -> Option<(K, V)>
    where
        K: Borrow<Q>,
    {
        let index = self
            .entries
            .iter()
            .position(|(stored, _)| stored.borrow() == key)?;
        self.entries.remove(index)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_zero_capacity() {
        assert!(matches!(LruCache::<String, u32>::new(0), Err(ZeroCapacity)));
    }

    #[test]
    fn evicts_least_recently_used_entry_and_reuses_removed_capacity() {
        let mut cache = LruCache::new(2).expect("positive cache capacity");
        assert!(cache.is_empty());
        assert_eq!(cache.get("missing"), None);
        assert_eq!(cache.insert(String::from("a"), 1), InsertOutcome::Inserted);
        assert_eq!(cache.insert(String::from("b"), 2), InsertOutcome::Inserted);
        assert_eq!(cache.len(), 2);
        assert_eq!(cache.get("a"), Some(&1));
        assert_eq!(cache.get("missing"), None);
        assert_eq!(cache.remove("missing"), None);
        assert_eq!(
            cache.insert(String::from("c"), 3),
            InsertOutcome::Evicted(String::from("b"), 2)
        );
        assert_eq!(cache.get("b"), None);
        assert_eq!(
            cache.insert(String::from("a"), 4),
            InsertOutcome::Replaced(1)
        );
        assert_eq!(cache.len(), 2);
        assert_eq!(
            cache.insert(String::from("d"), 5),
            InsertOutcome::Evicted(String::from("c"), 3)
        );
        assert_eq!(cache.remove("a"), Some(4));
        assert_eq!(cache.remove("a"), None);
        assert_eq!(cache.insert(String::from("e"), 6), InsertOutcome::Inserted);
        assert_eq!(cache.remove("d"), Some(5));
        assert_eq!(cache.remove("e"), Some(6));
        assert!(cache.is_empty());
    }

    #[test]
    fn single_entry_cache_replaces_and_evicts_values() {
        let mut single = LruCache::new(1).expect("positive cache capacity");
        assert_eq!(single.insert(1, 10), InsertOutcome::Inserted);
        assert_eq!(single.insert(1, 11), InsertOutcome::Replaced(10));
        assert_eq!(single.insert(2, 20), InsertOutcome::Evicted(1, 11));
        assert_eq!(single.get(&2), Some(&20));
    }
}
