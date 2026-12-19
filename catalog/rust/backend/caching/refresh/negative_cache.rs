//! Short-lived negative lookup results bounded by entry count.
use std::collections::VecDeque;
use std::num::{NonZeroU64, NonZeroUsize};

/// Caches confirmed absence, with FIFO eviction and per-record expiry.
#[derive(Debug)]
pub struct NegativeCache<K> {
    capacity: NonZeroUsize,
    lifetime: NonZeroU64,
    misses: VecDeque<(K, u64)>,
}
impl<K: Eq> NegativeCache<K> {
    /// Creates an empty cache of recent confirmed misses.
    #[must_use]
    pub fn new(capacity: NonZeroUsize, lifetime: NonZeroU64) -> Self {
        Self {
            capacity,
            lifetime,
            misses: VecDeque::new(),
        }
    }
    /// Records absence and replaces a former observation.
    pub fn record_missing(&mut self, key: K, now: u64) {
        self.invalidate(&key);
        if self.misses.len() == self.capacity.get() {
            self.misses.pop_front();
        }
        self.misses.push_back((key, now));
    }
    /// Checks for a current absence marker. A timestamp before observation is
    /// not treated as a confirmed miss.
    #[must_use]
    pub fn is_missing(&self, key: &K, now: u64) -> bool {
        self.misses.iter().any(|(existing, observed)| {
            existing == key
                && now
                    .checked_sub(*observed)
                    .is_some_and(|age| age < self.lifetime.get())
        })
    }
    /// Removes a negative result after creation or external invalidation.
    pub fn invalidate(&mut self, key: &K) {
        self.misses.retain(|(existing, _)| existing != key);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn expires_absence_at_exact_lifetime() {
        let mut cache =
            NegativeCache::new(NonZeroUsize::MIN, NonZeroU64::new(2).expect("positive"));
        cache.record_missing("a", 10);
        assert!(cache.is_missing(&"a", 11));
        assert!(!cache.is_missing(&"a", 12));
        assert!(!cache.is_missing(&"a", 9));
    }
    #[test]
    fn bounded_history_evicts_oldest_and_invalidation_clears_marker() {
        let mut cache = NegativeCache::new(NonZeroUsize::MIN, NonZeroU64::MAX);
        cache.record_missing("a", 0);
        cache.record_missing("b", 1);
        assert!(!cache.is_missing(&"a", 1));
        assert!(cache.is_missing(&"b", 1));
        cache.invalidate(&"b");
        assert!(!cache.is_missing(&"b", 1));
    }
    #[test]
    fn renews_existing_marker_without_duplicating_it() {
        let mut cache = NegativeCache::new(NonZeroUsize::MIN, NonZeroU64::MIN);
        cache.record_missing("a", 0);
        cache.record_missing("a", u64::MAX);
        assert!(cache.is_missing(&"a", u64::MAX));
        cache.invalidate(&"a");
        assert!(!cache.is_missing(&"a", u64::MAX));
    }
}
