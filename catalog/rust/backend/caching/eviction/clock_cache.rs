//! Bounded cache with CLOCK (second-chance) eviction over a fixed ring of slots.

use std::collections::HashMap;
use std::fmt;
use std::hash::Hash;

/// Why a [`ClockCache`] could not be created.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClockCacheConfigError {
    /// A cache must have positive capacity.
    ZeroCapacity,
    /// The requested slot storage could not be reserved.
    CapacityUnavailable,
}

impl fmt::Display for ClockCacheConfigError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ZeroCapacity => formatter.write_str("cache capacity must be positive"),
            Self::CapacityUnavailable => formatter.write_str("cache slots cannot be reserved"),
        }
    }
}

impl std::error::Error for ClockCacheConfigError {}

#[derive(Debug)]
struct Entry<K, V> {
    key: K,
    value: V,
    referenced: bool,
}

/// A fixed-capacity cache that evicts with the CLOCK algorithm.
///
/// Entries live in a ring of slots, each with a reference bit. Insertion
/// counts as a reference and sets the bit, as does a successful [`get`].
/// When a new key needs room, the clock hand sweeps from its current
/// position: a referenced entry gets a second chance (its bit is cleared
/// and the hand advances), and the first unreferenced entry is evicted.
/// Unlike an LRU cache, entries never move, so lookup is a hash lookup
/// plus one slot access and eviction touches only the swept slots.
///
/// ```
/// use app_components::clock_cache::ClockCache;
/// let mut cache = ClockCache::new(2)?;
/// assert_eq!(cache.insert("a", 1), None);
/// assert_eq!(cache.insert("b", 2), None);
/// assert_eq!(cache.get(&"a"), Some(&1));
/// assert_eq!(cache.insert("c", 3), Some(("a", 1)));
/// assert_eq!(cache.get(&"c"), Some(&3));
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
///
/// [`get`]: ClockCache::get
#[derive(Debug)]
pub struct ClockCache<K, V> {
    slots: Vec<Option<Entry<K, V>>>,
    index: HashMap<K, usize>,
    hand: usize,
}

impl<K: Eq + Hash + Clone, V> ClockCache<K, V> {
    /// Creates an empty cache with a positive entry limit.
    ///
    /// # Errors
    /// Returns [`ClockCacheConfigError::ZeroCapacity`] when `capacity`
    /// is zero, or [`ClockCacheConfigError::CapacityUnavailable`] when
    /// the requested slot storage cannot be reserved.
    pub fn new(capacity: usize) -> Result<Self, ClockCacheConfigError> {
        if capacity == 0 {
            return Err(ClockCacheConfigError::ZeroCapacity);
        }
        let mut slots = Vec::new();
        slots
            .try_reserve_exact(capacity)
            .map_err(|_| ClockCacheConfigError::CapacityUnavailable)?;
        slots.resize_with(capacity, || None);
        Ok(Self {
            slots,
            index: HashMap::new(),
            hand: 0,
        })
    }

    /// Looks up a key and sets its reference bit on a hit.
    ///
    /// The bit gives the entry a second chance the next time the clock
    /// hand reaches its slot. A miss changes nothing.
    pub fn get(&mut self, key: &K) -> Option<&V> {
        let slot = *self.index.get(key)?;
        let entry = self.slots.get_mut(slot)?.as_mut()?;
        entry.referenced = true;
        Some(&entry.value)
    }

    /// Inserts or replaces a key, returning the evicted pair if one was removed.
    ///
    /// Replacing an existing key updates its value in place, sets its
    /// reference bit, drops the old value and never evicts. A new key
    /// takes a free slot when one exists; otherwise the clock hand sweeps
    /// as described on the type and the evicted pair is returned. New
    /// entries start with their reference bit set.
    pub fn insert(&mut self, key: K, value: V) -> Option<(K, V)> {
        if let Some(&slot) = self.index.get(&key) {
            if let Some(entry) = self.slots.get_mut(slot).and_then(Option::as_mut) {
                entry.value = value;
                entry.referenced = true;
            }
            return None;
        }
        if self.index.len() < self.slots.len() {
            let slot = self.free_slot()?;
            self.place(slot, key, value);
            return None;
        }
        loop {
            let slot = self.hand;
            match self.slots.get_mut(slot).and_then(Option::as_mut) {
                Some(entry) if entry.referenced => {
                    entry.referenced = false;
                    self.hand = Self::next_slot(slot, self.slots.len());
                }
                Some(_) => {
                    let evicted = self.slots.get_mut(slot).and_then(Option::take);
                    if let Some(evicted) = evicted {
                        self.index.remove(&evicted.key);
                        let evicted_pair = (evicted.key, evicted.value);
                        self.place(slot, key, value);
                        return Some(evicted_pair);
                    }
                    self.hand = Self::next_slot(slot, self.slots.len());
                }
                None => {
                    self.place(slot, key, value);
                    return None;
                }
            }
        }
    }

    /// Returns whether a key is present, without setting its reference bit.
    ///
    /// Because this takes `&self`, a hit here does not give the entry a
    /// second chance; use [`get`](ClockCache::get) to protect an entry.
    #[must_use]
    pub fn contains(&self, key: &K) -> bool {
        self.index.contains_key(key)
    }

    /// Returns the number of cached entries.
    #[must_use]
    pub fn len(&self) -> usize {
        self.index.len()
    }

    /// Returns whether the cache contains no entries.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.index.is_empty()
    }

    /// Returns the maximum number of cached entries.
    #[must_use]
    pub fn capacity(&self) -> usize {
        self.slots.len()
    }

    fn place(&mut self, slot: usize, key: K, value: V) {
        self.index.insert(key.clone(), slot);
        if let Some(cell) = self.slots.get_mut(slot) {
            *cell = Some(Entry {
                key,
                value,
                referenced: true,
            });
        }
        self.hand = Self::next_slot(slot, self.slots.len());
    }

    fn free_slot(&self) -> Option<usize> {
        let capacity = self.slots.len();
        let mut slot = self.hand;
        for _ in 0..capacity {
            if self.slots.get(slot).is_some_and(Option::is_none) {
                return Some(slot);
            }
            slot = Self::next_slot(slot, capacity);
        }
        None
    }

    fn next_slot(slot: usize, capacity: usize) -> usize {
        let next = slot.saturating_add(1);
        if next >= capacity { 0 } else { next }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_zero_capacity() {
        assert!(matches!(
            ClockCache::<String, u32>::new(0),
            Err(ClockCacheConfigError::ZeroCapacity)
        ));
        assert!(
            ClockCacheConfigError::ZeroCapacity
                .to_string()
                .contains("positive")
        );
    }

    #[test]
    fn rejects_unrepresentable_slot_capacity() {
        assert!(matches!(
            ClockCache::<String, u32>::new(usize::MAX),
            Err(ClockCacheConfigError::CapacityUnavailable)
        ));
    }

    fn filled_three() -> ClockCache<&'static str, i32> {
        let mut cache = ClockCache::new(3).expect("positive capacity");
        cache.insert("a", 1);
        cache.insert("b", 2);
        cache.insert("c", 3);
        // Inserting "d" sweeps once, clearing every bit, then evicts "a".
        assert_eq!(cache.insert("d", 4), Some(("a", 1)));
        cache
    }

    #[test]
    fn inserts_below_capacity_without_eviction() {
        let mut cache = ClockCache::new(2).expect("positive capacity");
        assert!(cache.is_empty());
        assert_eq!(cache.capacity(), 2);
        assert_eq!(cache.get(&"missing"), None);
        assert_eq!(cache.insert("a", 1), None);
        assert_eq!(cache.insert("b", 2), None);
        assert_eq!(cache.len(), 2);
        assert_eq!(cache.get(&"b"), Some(&2));
        assert!(cache.contains(&"a"));
    }

    #[test]
    fn hand_wraps_and_evicts_after_clearing_bits() {
        let mut cache = ClockCache::new(2).expect("positive capacity");
        cache.insert("a", 1);
        cache.insert("b", 2);
        // Both bits are set, so the hand clears "a", clears "b", wraps,
        // and only then evicts "a".
        assert_eq!(cache.insert("c", 3), Some(("a", 1)));
        assert_eq!(cache.get(&"a"), None);
        assert_eq!(cache.len(), 2);
    }

    #[test]
    fn referenced_entry_gets_a_second_chance() {
        let mut cache = filled_three();
        // "b" and "c" now have cleared bits and the hand rests on "b".
        assert_eq!(cache.get(&"b"), Some(&2));
        assert_eq!(cache.insert("e", 5), Some(("c", 3)));
        assert!(cache.contains(&"b"));
        assert!(cache.contains(&"d"));
        assert!(cache.contains(&"e"));
    }

    #[test]
    fn contains_does_not_set_the_reference_bit() {
        let mut cache = filled_three();
        assert!(cache.contains(&"b"));
        assert_eq!(cache.insert("e", 5), Some(("b", 2)));
    }

    #[test]
    fn replacing_a_key_updates_value_and_sets_its_bit() {
        let mut cache = filled_three();
        assert_eq!(cache.insert("b", 20), None);
        assert_eq!(cache.len(), 3);
        assert_eq!(cache.insert("e", 5), Some(("c", 3)));
        assert_eq!(cache.get(&"b"), Some(&20));
    }

    #[test]
    fn single_entry_cache_replaces_then_evicts() {
        let mut cache = ClockCache::new(1).expect("positive capacity");
        assert_eq!(cache.insert(1, 10), None);
        assert_eq!(cache.insert(1, 11), None);
        assert_eq!(cache.insert(2, 20), Some((1, 11)));
        assert_eq!(cache.get(&2), Some(&20));
        assert_eq!(cache.len(), 1);
    }
}
