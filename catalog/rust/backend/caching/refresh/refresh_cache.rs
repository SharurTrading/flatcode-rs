//! Compose freshness windows with generation-fenced refresh completion.
use crate::cache_fill_gate::{CacheFillGate, FillError};
use crate::freshness_window::{Freshness, freshness_window};
use std::collections::BTreeMap;
use std::num::NonZeroU64;

/// A read outcome with an explicit freshness classification.
#[derive(Debug, PartialEq, Eq)]
pub enum CacheRead<'a, V> {
    /// No usable entry exists.
    Miss,
    /// The stored entry may be served and needs no refresh.
    Fresh(&'a V),
    /// The stored entry may be served while refreshing.
    Stale(&'a V),
}

/// A cache and refresh coordinator for a single mutable owner.
#[derive(Debug)]
pub struct RefreshCache<K, V> {
    fill: CacheFillGate<K>,
    entries: BTreeMap<K, (V, u64)>,
    fresh_ticks: u64,
    stale_ticks: u64,
}
impl<K: Clone + Ord, V> RefreshCache<K, V> {
    /// Creates a cache with common fresh and stale lifetimes.
    #[must_use]
    pub fn new(fresh_ticks: u64, stale_ticks: u64) -> Self {
        Self {
            fill: CacheFillGate::new(),
            entries: BTreeMap::new(),
            fresh_ticks,
            stale_ticks,
        }
    }
    /// Reads a usable value; returns `None` when the read clock precedes storage.
    #[must_use]
    pub fn lookup(&self, key: &K, now: u64) -> Option<CacheRead<'_, V>> {
        let Some((value, stored_at)) = self.entries.get(key) else {
            return Some(CacheRead::Miss);
        };
        Some(
            match freshness_window(*stored_at, now, self.fresh_ticks, self.stale_ticks)? {
                Freshness::Fresh => CacheRead::Fresh(value),
                Freshness::Stale => CacheRead::Stale(value),
                Freshness::Expired => CacheRead::Miss,
            },
        )
    }
    /// Starts a refresh for a key.
    /// # Errors
    /// Rejects concurrent refresh or exhausted generation counter.
    pub fn begin(&mut self, key: K) -> Result<NonZeroU64, FillError<K>> {
        self.fill.begin(key)
    }
    /// Completes a current refresh. Returns the unused value if the generation
    /// is obsolete or its timestamp would regress the stored timestamp.
    /// # Errors
    /// Returns the value without applying it on rejected completion.
    pub fn complete(
        &mut self,
        key: &K,
        generation: NonZeroU64,
        value: V,
        now: u64,
    ) -> Result<(), V> {
        if !self.fill.finish(key, generation)
            || self.entries.get(key).is_some_and(|(_, at)| now < *at)
        {
            return Err(value);
        }
        self.entries.insert(key.clone(), (value, now));
        Ok(())
    }
    /// Ends a failed refresh without removing the existing value.
    pub fn failed(&mut self, key: &K, generation: NonZeroU64) -> bool {
        self.fill.finish(key, generation)
    }
    /// Removes the value and prevents a pending refresh from writing it again.
    pub fn invalidate(&mut self, key: &K) {
        self.fill.invalidate(key);
        self.entries.remove(key);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stale_value_remains_available_while_refresh_is_in_flight() {
        let mut cache = RefreshCache::new(2, 3);
        let first = cache.begin("a").expect("new fill");
        assert_eq!(cache.complete(&"a", first, 10, 5), Ok(()));
        assert_eq!(cache.lookup(&"a", 6), Some(CacheRead::Fresh(&10)));
        let refresh = cache.begin("a").expect("refresh");
        assert_eq!(cache.lookup(&"a", 7), Some(CacheRead::Stale(&10)));
        assert_eq!(cache.lookup(&"a", 10), Some(CacheRead::Miss));
        assert_eq!(cache.complete(&"a", refresh, 20, 10), Ok(()));
        assert_eq!(cache.lookup(&"a", 10), Some(CacheRead::Fresh(&20)));
    }
    #[test]
    fn invalidation_blocks_obsolete_fill_and_replacement_is_independent() {
        let mut cache = RefreshCache::new(1, 1);
        let old = cache.begin("a").expect("new fill");
        cache.invalidate(&"a");
        let new = cache.begin("a").expect("next fill");
        assert_eq!(cache.complete(&"a", old, 1, 4), Err(1));
        assert_eq!(cache.lookup(&"a", 4), Some(CacheRead::Miss));
        assert_eq!(cache.complete(&"a", new, 2, 4), Ok(()));
    }
    #[test]
    fn failed_or_regressing_refresh_leaves_last_value_available() {
        let mut cache = RefreshCache::new(1, 1);
        let first = cache.begin("a").expect("initial fill");
        assert_eq!(cache.complete(&"a", first, 1, 5), Ok(()));
        let next = cache.begin("a").expect("new fill");
        assert_eq!(cache.complete(&"a", next, 2, 4), Err(2));
        let next = cache.begin("a").expect("another fill");
        assert!(cache.failed(&"a", next));
        assert_eq!(cache.lookup(&"a", 4), None);
        assert_eq!(cache.lookup(&"a", 5), Some(CacheRead::Fresh(&1)));
    }
}
