//! A hash map with a fixed entry limit and first-in, first-out eviction.

use std::collections::hash_map::Entry;
use std::collections::{HashMap, VecDeque};
use std::fmt;
use std::hash::Hash;

/// A bounded map must have positive capacity.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ZeroCapacity;

impl fmt::Display for ZeroCapacity {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("map capacity must be positive")
    }
}

impl std::error::Error for ZeroCapacity {}

/// A map that evicts its oldest inserted entry when a new key needs room.
///
/// Eviction follows insertion order only: reads never refresh an entry, and
/// replacing an existing key keeps its original eviction position. That is
/// the difference from an LRU cache, where access promotes entries.
///
/// ```
/// use app_components::bounded_map::BoundedMap;
/// let mut map = BoundedMap::new(2)?;
/// assert_eq!(map.insert("a", 1), (None, None));
/// assert_eq!(map.insert("b", 2), (None, None));
/// assert_eq!(map.insert("c", 3), (None, Some(("a", 1))));
/// assert_eq!(map.get(&"a"), None);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug)]
pub struct BoundedMap<K, V> {
    capacity: usize,
    entries: HashMap<K, V>,
    insertion_order: VecDeque<K>,
}

impl<K: Eq + Hash + Clone, V> BoundedMap<K, V> {
    /// Creates an empty map with a positive entry limit.
    ///
    /// # Errors
    /// Returns [`ZeroCapacity`] when `capacity` is zero.
    pub fn new(capacity: usize) -> Result<Self, ZeroCapacity> {
        if capacity == 0 {
            return Err(ZeroCapacity);
        }
        Ok(Self {
            capacity,
            entries: HashMap::new(),
            insertion_order: VecDeque::new(),
        })
    }

    /// Inserts a key and value, returning `(previous, evicted)`.
    ///
    /// `previous` is the replaced value when `key` already existed; a
    /// replacement never evicts and never changes eviction order. `evicted`
    /// is the oldest inserted pair, present only when a new key arrived at
    /// capacity.
    pub fn insert(&mut self, key: K, value: V) -> (Option<V>, Option<(K, V)>) {
        match self.entries.entry(key) {
            Entry::Occupied(mut entry) => (Some(entry.insert(value)), None),
            Entry::Vacant(entry) => {
                self.insertion_order.push_back(entry.key().clone());
                entry.insert(value);
                let evicted = if self.entries.len() > self.capacity {
                    self.insertion_order
                        .pop_front()
                        .and_then(|oldest| self.entries.remove(&oldest).map(|old| (oldest, old)))
                } else {
                    None
                };
                (None, evicted)
            }
        }
    }

    /// Returns the value for a key without changing eviction order.
    #[must_use]
    pub fn get(&self, key: &K) -> Option<&V> {
        self.entries.get(key)
    }

    /// Removes a key and returns its value if present.
    pub fn remove(&mut self, key: &K) -> Option<V> {
        let value = self.entries.remove(key)?;
        if let Some(position) = self.insertion_order.iter().position(|stored| stored == key) {
            self.insertion_order.remove(position);
        }
        Some(value)
    }

    /// Returns whether a key is present.
    #[must_use]
    pub fn contains(&self, key: &K) -> bool {
        self.entries.contains_key(key)
    }

    /// Returns the number of stored entries.
    #[must_use]
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Returns whether the map stores no entries.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Returns the maximum number of stored entries.
    #[must_use]
    pub const fn capacity(&self) -> usize {
        self.capacity
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_zero_capacity() {
        assert!(matches!(BoundedMap::<u32, u32>::new(0), Err(ZeroCapacity)));
        assert!(ZeroCapacity.to_string().contains("positive"));
    }

    #[test]
    fn inserts_and_reads_without_eviction_below_capacity() {
        let mut map = BoundedMap::new(3).expect("positive capacity");
        assert!(map.is_empty());
        assert_eq!(map.capacity(), 3);
        assert_eq!(map.get(&"missing"), None);
        assert!(!map.contains(&"missing"));

        assert_eq!(map.insert("a", 1), (None, None));
        assert_eq!(map.insert("b", 2), (None, None));

        assert_eq!(map.len(), 2);
        assert_eq!(map.get(&"a"), Some(&1));
        assert!(map.contains(&"b"));
    }

    #[test]
    fn new_key_at_capacity_evicts_oldest_insertion() {
        let mut map = BoundedMap::new(2).expect("positive capacity");
        map.insert("a", 1);
        map.insert("b", 2);

        assert_eq!(map.insert("c", 3), (None, Some(("a", 1))));

        assert_eq!(map.len(), 2);
        assert_eq!(map.get(&"a"), None);
        assert_eq!(map.get(&"b"), Some(&2));
        assert_eq!(map.get(&"c"), Some(&3));
        assert_eq!(map.insert("d", 4), (None, Some(("b", 2))));
    }

    #[test]
    fn replacing_a_key_keeps_its_eviction_position() {
        let mut map = BoundedMap::new(2).expect("positive capacity");
        map.insert("a", 1);
        map.insert("b", 2);

        assert_eq!(map.insert("a", 10), (Some(1), None));
        assert_eq!(map.len(), 2);
        // "a" was not refreshed, so it is still the eviction victim.
        assert_eq!(map.insert("c", 3), (None, Some(("a", 10))));
        assert_eq!(map.get(&"b"), Some(&2));
    }

    #[test]
    fn reads_do_not_refresh_eviction_order() {
        let mut map = BoundedMap::new(2).expect("positive capacity");
        map.insert(String::from("a"), 1);
        map.insert(String::from("b"), 2);
        assert_eq!(map.get(&String::from("a")), Some(&1));

        let (_, evicted) = map.insert(String::from("c"), 3);

        assert_eq!(evicted, Some((String::from("a"), 1)));
    }

    #[test]
    fn remove_returns_value_and_frees_capacity_in_order() {
        let mut map = BoundedMap::new(2).expect("positive capacity");
        map.insert("a", 1);
        map.insert("b", 2);
        assert_eq!(map.remove(&"missing"), None);
        assert_eq!(map.len(), 2);

        assert_eq!(map.remove(&"a"), Some(1));
        assert_eq!(map.remove(&"a"), None);
        assert_eq!(map.insert("c", 3), (None, None));
        assert_eq!(map.insert("d", 4), (None, Some(("b", 2))));
        assert_eq!(map.len(), 2);
    }

    #[test]
    fn single_entry_map_replaces_then_evicts() {
        let mut map = BoundedMap::new(1).expect("positive capacity");
        assert_eq!(map.insert(1, 10), (None, None));
        assert_eq!(map.insert(1, 11), (Some(10), None));
        assert_eq!(map.insert(2, 20), (None, Some((1, 11))));
        assert_eq!(map.get(&2), Some(&20));
        assert_eq!(map.len(), 1);
    }
}
