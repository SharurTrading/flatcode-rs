//! Dirty write tracking with exact-revision completion.
use std::collections::BTreeMap;

/// Tracks the newest outstanding dirty revision per key.
#[derive(Debug)]
pub struct WritebackTracker<K> {
    dirty: BTreeMap<K, u64>,
}
impl<K: Ord> Default for WritebackTracker<K> {
    fn default() -> Self {
        Self::new()
    }
}
impl<K: Ord> WritebackTracker<K> {
    /// Creates an empty tracker.
    #[must_use]
    pub fn new() -> Self {
        Self {
            dirty: BTreeMap::new(),
        }
    }
    /// Marks a revision dirty, retaining a newer already-outstanding revision.
    pub fn mark(&mut self, key: K, revision: u64) {
        self.dirty
            .entry(key)
            .and_modify(|current| *current = (*current).max(revision))
            .or_insert(revision);
    }
    /// Iterates dirty keys in key order with the revision to flush.
    pub fn pending(&self) -> impl Iterator<Item = (&K, u64)> {
        self.dirty.iter().map(|(key, revision)| (key, *revision))
    }
    /// Clears a key when its currently dirty revision was persisted.
    pub fn acknowledge(&mut self, key: &K, revision: u64) -> bool {
        if self.dirty.get(key) != Some(&revision) {
            return false;
        }
        self.dirty.remove(key);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn new_edit_survives_acknowledgement_for_older_flush() {
        let mut tracker = WritebackTracker::new();
        tracker.mark("a", 1);
        tracker.mark("a", 2);
        assert!(!tracker.acknowledge(&"a", 1));
        assert_eq!(tracker.pending().collect::<Vec<_>>(), vec![(&"a", 2)]);
        assert!(tracker.acknowledge(&"a", 2));
        assert_eq!(tracker.pending().count(), 0);
    }
    #[test]
    fn out_of_order_dirty_marks_do_not_regress_pending_revision() {
        let mut tracker = WritebackTracker::new();
        tracker.mark("a", u64::MAX);
        tracker.mark("a", 0);
        assert_eq!(
            tracker.pending().collect::<Vec<_>>(),
            vec![(&"a", u64::MAX)]
        );
    }
    #[test]
    fn unrelated_and_duplicate_completion_cannot_clear_dirty_key() {
        let mut tracker = WritebackTracker::new();
        tracker.mark("a", 0);
        assert!(!tracker.acknowledge(&"b", 0));
        assert!(!tracker.acknowledge(&"a", 1));
        assert!(tracker.acknowledge(&"a", 0));
        assert!(!tracker.acknowledge(&"a", 0));
    }
}
