//! A FIFO cache with total weight budget and explicit eviction results.
use crate::weighted_eviction::weighted_eviction;
use std::{collections::VecDeque, num::NonZeroU64};

/// Cached items removed by inserting a new value.
#[derive(Debug, PartialEq, Eq)]
pub struct CacheChanges<K, V> {
    /// Former value for the same key if it existed.
    pub replaced: Option<V>,
    /// Oldest-first entries removed to accommodate the new insertion.
    pub evicted: Vec<(K, V)>,
}

/// In-memory cache constrained by positive caller-defined entry weights.
#[derive(Debug)]
pub struct WeightedFifoCache<K, V> {
    capacity: NonZeroU64,
    entries: VecDeque<(K, V, NonZeroU64)>,
}
impl<K: Eq, V> WeightedFifoCache<K, V> {
    /// Creates an empty weighted cache.
    #[must_use]
    pub fn new(capacity: NonZeroU64) -> Self {
        Self {
            capacity,
            entries: VecDeque::new(),
        }
    }
    /// Borrows a cached value without changing FIFO order.
    #[must_use]
    pub fn get(&self, key: &K) -> Option<&V> {
        self.entries
            .iter()
            .find(|(existing, _, _)| existing == key)
            .map(|(_, value, _)| value)
    }
    /// Inserts or replaces an entry and returns the resulting removals.
    /// # Errors
    /// Returns the entire incoming entry if its weight cannot fit the budget.
    pub fn insert(
        &mut self,
        key: K,
        value: V,
        weight: NonZeroU64,
    ) -> Result<CacheChanges<K, V>, (K, V, NonZeroU64)> {
        let former = self
            .entries
            .iter()
            .position(|(existing, _, _)| *existing == key);
        let weights: Vec<_> = self
            .entries
            .iter()
            .enumerate()
            .filter_map(|(index, (_, _, weight))| (Some(index) != former).then_some(*weight))
            .collect();
        let Some(evictions) = weighted_eviction(&weights, weight, self.capacity) else {
            return Err((key, value, weight));
        };
        let replaced = former
            .and_then(|index| self.entries.remove(index))
            .map(|(_, value, _)| value);
        let evicted = self
            .entries
            .drain(..evictions)
            .map(|(key, value, _)| (key, value))
            .collect();
        self.entries.push_back((key, value, weight));
        Ok(CacheChanges { replaced, evicted })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn evicts_multiple_oldest_entries_to_fit_new_weight() {
        let mut cache = WeightedFifoCache::new(NonZeroU64::new(3).expect("positive"));
        for key in ["a", "b", "c"] {
            assert_eq!(
                cache.insert(key, key, NonZeroU64::MIN),
                Ok(CacheChanges {
                    replaced: None,
                    evicted: vec![]
                })
            );
        }
        assert_eq!(cache.get(&"a"), Some(&"a"));
        assert_eq!(
            cache.insert("d", "d", NonZeroU64::new(3).expect("positive")),
            Ok(CacheChanges {
                replaced: None,
                evicted: vec![("a", "a"), ("b", "b"), ("c", "c")]
            })
        );
        assert_eq!(cache.get(&"a"), None);
        assert_eq!(cache.get(&"d"), Some(&"d"));
    }
    #[test]
    fn replacement_reclaims_own_weight_and_becomes_newest() {
        let mut cache = WeightedFifoCache::new(NonZeroU64::new(2).expect("positive"));
        assert!(cache.insert("a", 1, NonZeroU64::MIN).is_ok());
        assert!(cache.insert("b", 2, NonZeroU64::MIN).is_ok());
        assert_eq!(
            cache.insert("a", 3, NonZeroU64::MIN),
            Ok(CacheChanges {
                replaced: Some(1),
                evicted: vec![]
            })
        );
        assert_eq!(
            cache.insert("c", 4, NonZeroU64::MIN),
            Ok(CacheChanges {
                replaced: None,
                evicted: vec![("b", 2)]
            })
        );
    }
    #[test]
    fn oversized_replacement_leaves_old_value_and_others_intact() {
        let mut cache = WeightedFifoCache::new(NonZeroU64::MIN);
        assert!(cache.insert("a", 1, NonZeroU64::MIN).is_ok());
        assert_eq!(
            cache.insert("a", 2, NonZeroU64::MAX),
            Err(("a", 2, NonZeroU64::MAX))
        );
        assert_eq!(cache.get(&"a"), Some(&1));
    }
}
