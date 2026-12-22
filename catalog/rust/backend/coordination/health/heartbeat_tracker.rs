//! Last-seen heartbeat ticks per key with staleness queries.

use std::collections::HashMap;
use std::hash::Hash;

/// Tracks the newest heartbeat tick observed for each key.
#[derive(Debug)]
pub struct HeartbeatTracker<K: Eq + Hash + Clone> {
    last_seen_ticks: HashMap<K, u64>,
}

impl<K: Eq + Hash + Clone> HeartbeatTracker<K> {
    /// Creates an empty tracker.
    #[must_use]
    pub fn new() -> Self {
        Self {
            last_seen_ticks: HashMap::new(),
        }
    }

    /// Records a heartbeat, keeping the newest tick per key.
    ///
    /// A beat older than the stored tick is ignored, so out-of-order
    /// delivery cannot make a live key look stale.
    pub fn beat(&mut self, key: K, now_tick: u64) {
        self.last_seen_ticks
            .entry(key)
            .and_modify(|tick| *tick = (*tick).max(now_tick))
            .or_insert(now_tick);
    }

    /// Returns the newest tick for a key, or `None` if never seen.
    #[must_use]
    pub fn last_seen(&self, key: &K) -> Option<u64> {
        self.last_seen_ticks.get(key).copied()
    }

    /// Returns ticks since the key was last seen, or `None` if never seen.
    ///
    /// A last-seen tick in the future yields an age of zero.
    #[must_use]
    pub fn age_ticks(&self, key: &K, now_tick: u64) -> Option<u64> {
        self.last_seen_ticks
            .get(key)
            .map(|tick| now_tick.saturating_sub(*tick))
    }

    /// Returns keys idle for more than `timeout_ticks`, in unspecified order.
    ///
    /// A key whose last-seen tick lies in the future is never stale.
    #[must_use]
    pub fn stale_keys(&self, now_tick: u64, timeout_ticks: u64) -> Vec<K> {
        self.last_seen_ticks
            .iter()
            .filter(|(_, tick)| now_tick.saturating_sub(**tick) > timeout_ticks)
            .map(|(key, _)| key.clone())
            .collect()
    }

    /// Removes a key and returns its last-seen tick, if present.
    pub fn remove(&mut self, key: &K) -> Option<u64> {
        self.last_seen_ticks.remove(key)
    }

    /// Returns the number of tracked keys.
    #[must_use]
    pub fn len(&self) -> usize {
        self.last_seen_ticks.len()
    }

    /// Returns whether no keys are tracked.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.last_seen_ticks.is_empty()
    }
}

impl<K: Eq + Hash + Clone> Default for HeartbeatTracker<K> {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unknown_key_has_no_last_seen_or_age() {
        let tracker: HeartbeatTracker<&str> = HeartbeatTracker::new();
        assert!(tracker.is_empty());
        assert_eq!(tracker.len(), 0);
        assert_eq!(tracker.last_seen(&"a"), None);
        assert_eq!(tracker.age_ticks(&"a", 10), None);
    }

    #[test]
    fn beat_records_and_updates_last_seen() {
        let mut tracker = HeartbeatTracker::new();
        tracker.beat("a", 5);
        tracker.beat("a", 9);
        assert_eq!(tracker.last_seen(&"a"), Some(9));
        assert_eq!(tracker.age_ticks(&"a", 12), Some(3));
        assert_eq!(tracker.len(), 1);
    }

    #[test]
    fn older_beat_is_ignored() {
        let mut tracker = HeartbeatTracker::new();
        tracker.beat("a", 10);
        tracker.beat("a", 4);
        assert_eq!(tracker.last_seen(&"a"), Some(10));
        assert_eq!(tracker.age_ticks(&"a", 10), Some(0));
    }

    #[test]
    fn stale_keys_reports_only_keys_past_timeout() {
        let mut tracker = HeartbeatTracker::new();
        tracker.beat("old", 0);
        tracker.beat("edge", 5);
        tracker.beat("fresh", 14);
        // At tick 15 with timeout 10: ages 15, 10, 1; only 15 exceeds 10.
        assert_eq!(tracker.stale_keys(15, 10), vec!["old"]);
        assert_eq!(tracker.len(), 3);
    }

    #[test]
    fn future_last_seen_is_never_stale() {
        let mut tracker = HeartbeatTracker::new();
        tracker.beat("a", 100);
        assert_eq!(tracker.stale_keys(10, 0), [] as [&str; 0]);
        assert_eq!(tracker.age_ticks(&"a", 10), Some(0));
    }

    #[test]
    fn remove_returns_tick_and_forgets_key() {
        let mut tracker = HeartbeatTracker::new();
        tracker.beat("a", 7);
        assert_eq!(tracker.remove(&"a"), Some(7));
        assert_eq!(tracker.remove(&"a"), None);
        assert_eq!(tracker.last_seen(&"a"), None);
        assert!(tracker.is_empty());
    }
}
