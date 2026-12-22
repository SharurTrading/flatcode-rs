//! In-flight request deduplication roles: one leader, many followers.

use std::collections::HashMap;
use std::collections::hash_map::Entry;
use std::hash::Hash;

/// Role assigned when work for a key begins.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DedupRole {
    /// First begin for the key; this caller performs the work.
    Leader,
    /// Work is already in flight; this caller waits for the leader.
    Follower {
        /// Followers so far for the key, including this caller.
        waiters: usize,
    },
}

/// Tracks which keys have work in flight and how many callers wait.
///
/// Pure bookkeeping: the caller performs leader work, shares its
/// outcome with followers, and calls `finish` when done.
#[derive(Debug)]
pub struct InflightDedup<K: Eq + Hash + Clone> {
    waiters: HashMap<K, usize>,
}

impl<K: Eq + Hash + Clone> Default for InflightDedup<K> {
    fn default() -> Self {
        Self::new()
    }
}

impl<K: Eq + Hash + Clone> InflightDedup<K> {
    /// Creates an empty deduplication tracker.
    #[must_use]
    pub fn new() -> Self {
        Self {
            waiters: HashMap::new(),
        }
    }

    /// Begins work for a key, assigning leader or follower role.
    pub fn begin(&mut self, key: K) -> DedupRole {
        match self.waiters.entry(key) {
            Entry::Vacant(entry) => {
                entry.insert(0);
                DedupRole::Leader
            }
            Entry::Occupied(mut entry) => {
                let waiters = entry.get().saturating_add(1);
                entry.insert(waiters);
                DedupRole::Follower { waiters }
            }
        }
    }

    /// Ends work for a key, returning how many followers were waiting.
    ///
    /// Returns `None` when the key has no work in flight.
    pub fn finish(&mut self, key: &K) -> Option<usize> {
        self.waiters.remove(key)
    }

    /// Returns whether a key currently has work in flight.
    #[must_use]
    pub fn is_inflight(&self, key: &K) -> bool {
        self.waiters.contains_key(key)
    }

    /// Returns followers waiting on a key; unknown keys read 0.
    #[must_use]
    pub fn waiter_count(&self, key: &K) -> usize {
        self.waiters.get(key).map_or(0, |&count| count)
    }

    /// Returns how many distinct keys have work in flight.
    #[must_use]
    pub fn inflight_count(&self) -> usize {
        self.waiters.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_begin_leads_and_later_begins_follow() {
        let mut dedup = InflightDedup::new();
        assert_eq!(dedup.begin("report"), DedupRole::Leader);
        assert_eq!(dedup.begin("report"), DedupRole::Follower { waiters: 1 });
        assert_eq!(dedup.begin("report"), DedupRole::Follower { waiters: 2 });
        assert_eq!(dedup.waiter_count(&"report"), 2);
        assert!(dedup.is_inflight(&"report"));
    }

    #[test]
    fn finish_reports_waiters_and_clears_the_key() {
        let mut dedup = InflightDedup::new();
        assert_eq!(dedup.begin("report"), DedupRole::Leader);
        assert_eq!(dedup.begin("report"), DedupRole::Follower { waiters: 1 });
        assert_eq!(dedup.finish(&"report"), Some(1));
        assert!(!dedup.is_inflight(&"report"));
        assert_eq!(dedup.waiter_count(&"report"), 0);
        assert_eq!(dedup.inflight_count(), 0);
    }

    #[test]
    fn finish_without_followers_reports_zero_waiters() {
        let mut dedup = InflightDedup::new();
        assert_eq!(dedup.begin("solo"), DedupRole::Leader);
        assert_eq!(dedup.finish(&"solo"), Some(0));
    }

    #[test]
    fn finishing_an_unknown_key_changes_nothing() {
        let mut dedup = InflightDedup::new();
        assert_eq!(dedup.finish(&"missing"), None);
        assert_eq!(dedup.begin("known"), DedupRole::Leader);
        assert_eq!(dedup.finish(&"missing"), None);
        assert!(dedup.is_inflight(&"known"));
        assert_eq!(dedup.inflight_count(), 1);
    }

    #[test]
    fn key_can_lead_again_after_finish() {
        let mut dedup = InflightDedup::new();
        assert_eq!(dedup.begin("report"), DedupRole::Leader);
        assert_eq!(dedup.begin("report"), DedupRole::Follower { waiters: 1 });
        assert_eq!(dedup.finish(&"report"), Some(1));
        assert_eq!(dedup.begin("report"), DedupRole::Leader);
        assert_eq!(dedup.waiter_count(&"report"), 0);
    }

    #[test]
    fn keys_are_tracked_independently() {
        let mut dedup = InflightDedup::new();
        assert_eq!(dedup.begin("a"), DedupRole::Leader);
        assert_eq!(dedup.begin("b"), DedupRole::Leader);
        assert_eq!(dedup.begin("a"), DedupRole::Follower { waiters: 1 });
        assert_eq!(dedup.inflight_count(), 2);
        assert_eq!(dedup.finish(&"a"), Some(1));
        assert_eq!(dedup.inflight_count(), 1);
        assert!(dedup.is_inflight(&"b"));
        assert_eq!(dedup.waiter_count(&"b"), 0);
    }
}
