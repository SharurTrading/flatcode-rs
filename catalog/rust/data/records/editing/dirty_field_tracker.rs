//! Track dirty fields between a live draft and an acknowledged snapshot.
//!
//! Async save acknowledgements update the baseline snapshot without discarding
//! edits made to the draft while the save request was in flight.
//!
//! ```rust
//! use app_components::dirty_field_tracker::DirtyFieldTracker;
//! use std::collections::{BTreeMap, BTreeSet};
//!
//! let mut tracker = DirtyFieldTracker::new(BTreeMap::from([("a", "v1"), ("b", "v1")]));
//! tracker.set_field("a", "v2");
//! let in_flight = tracker.begin_save();
//! tracker.set_field("a", "v3"); // edited again while saving
//! tracker.acknowledge_save(&in_flight, in_flight.clone());
//! assert_eq!(tracker.diff().modified, vec![&"a"]);
//! assert_eq!(tracker.draft().get(&"a"), Some(&"v3"));
//! ```

use std::collections::{BTreeMap, BTreeSet};

/// Keys differing between the acknowledged snapshot and the live draft.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DirtyDiff<'a, K> {
    /// Keys present in the draft but absent from the acknowledged snapshot.
    pub added: Vec<&'a K>,
    /// Keys present in both whose values differ.
    pub modified: Vec<&'a K>,
    /// Keys present in the acknowledged snapshot but removed from the draft.
    pub removed: Vec<&'a K>,
}

impl<K> DirtyDiff<'_, K> {
    /// Returns whether any key was added, modified, or removed.
    #[must_use]
    pub fn is_dirty(&self) -> bool {
        !self.added.is_empty() || !self.modified.is_empty() || !self.removed.is_empty()
    }
}

/// Computes added, modified, and removed keys between two snapshots in
/// ascending key order.
#[must_use]
pub fn diff_fields<'a, K: Ord, V: Eq>(
    acknowledged: &'a BTreeMap<K, V>,
    draft: &'a BTreeMap<K, V>,
) -> DirtyDiff<'a, K> {
    let mut added = Vec::new();
    let mut modified = Vec::new();
    let mut removed = Vec::new();

    for (key, draft_val) in draft {
        match acknowledged.get(key) {
            None => added.push(key),
            Some(ack_val) if ack_val != draft_val => modified.push(key),
            Some(_) => {}
        }
    }
    for key in acknowledged.keys() {
        if !draft.contains_key(key) {
            removed.push(key);
        }
    }

    DirtyDiff {
        added,
        modified,
        removed,
    }
}

/// Maintains an acknowledged record snapshot alongside an editable live draft.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DirtyFieldTracker<K, V> {
    acknowledged: BTreeMap<K, V>,
    draft: BTreeMap<K, V>,
}

impl<K: Ord + Clone, V: Clone> DirtyFieldTracker<K, V> {
    /// Creates a clean tracker initialized from `initial`.
    #[must_use]
    pub fn new(initial: BTreeMap<K, V>) -> Self {
        let draft = initial.clone();
        Self {
            acknowledged: initial,
            draft,
        }
    }

    /// Borrows the last acknowledged snapshot.
    #[must_use]
    pub const fn acknowledged(&self) -> &BTreeMap<K, V> {
        &self.acknowledged
    }

    /// Borrows the current live draft.
    #[must_use]
    pub const fn draft(&self) -> &BTreeMap<K, V> {
        &self.draft
    }

    /// Sets or updates a field on the live draft, returning its previous value.
    pub fn set_field(&mut self, key: K, value: V) -> Option<V> {
        self.draft.insert(key, value)
    }

    /// Removes a field from the live draft, returning its previous value.
    pub fn remove_field(&mut self, key: &K) -> Option<V> {
        self.draft.remove(key)
    }

    /// Resets the live draft back to the last acknowledged snapshot.
    pub fn revert_to_acknowledged(&mut self) {
        self.draft = self.acknowledged.clone();
    }

    /// Captures a clone of the current draft to submit to an async save.
    #[must_use]
    pub fn begin_save(&self) -> BTreeMap<K, V> {
        self.draft.clone()
    }

    /// Applies an acknowledged snapshot returned from an async save.
    ///
    /// For any field whose draft value still equals `sent_snapshot` (untouched
    /// while saving), server normalizations in `acked_snapshot` are adopted in
    /// the draft as well. Fields edited while the save was in flight keep their
    /// newer draft values and remain dirty relative to `acked_snapshot`.
    pub fn acknowledge_save(
        &mut self,
        sent_snapshot: &BTreeMap<K, V>,
        acked_snapshot: BTreeMap<K, V>,
    ) where
        V: Eq,
    {
        let keys: BTreeSet<K> = sent_snapshot
            .keys()
            .chain(acked_snapshot.keys())
            .cloned()
            .collect();
        for key in keys {
            let untouched_during_save = self.draft.get(&key) == sent_snapshot.get(&key);
            if untouched_during_save {
                if let Some(val) = acked_snapshot.get(&key) {
                    self.draft.insert(key, val.clone());
                } else {
                    self.draft.remove(&key);
                }
            }
        }
        self.acknowledged = acked_snapshot;
    }

    /// Computes the current dirty field diff between `acknowledged` and `draft`.
    #[must_use]
    pub fn diff(&self) -> DirtyDiff<'_, K>
    where
        V: Eq,
    {
        diff_fields(&self.acknowledged, &self.draft)
    }

    /// Returns whether the live draft differs from the acknowledged snapshot.
    #[must_use]
    pub fn is_dirty(&self) -> bool
    where
        V: Eq,
    {
        self.acknowledged != self.draft
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_added_modified_and_removed_fields_in_key_order() {
        let mut tracker = DirtyFieldTracker::new(BTreeMap::from([("a", 1), ("b", 2), ("c", 3)]));
        assert!(!tracker.is_dirty());
        assert_eq!(tracker.diff().added, [] as [&&str; 0]);
        tracker.set_field("d", 4);
        tracker.set_field("b", 20);
        tracker.remove_field(&"a");
        let diff = tracker.diff();
        assert!(diff.is_dirty());
        assert_eq!(diff.added, vec![&"d"]);
        assert_eq!(diff.modified, vec![&"b"]);
        assert_eq!(diff.removed, vec![&"a"]);
        tracker.revert_to_acknowledged();
        assert!(!tracker.is_dirty());
    }

    #[test]
    fn preserves_concurrent_edits_and_adopts_server_normalization_for_untouched_fields() {
        let mut tracker = DirtyFieldTracker::new(BTreeMap::from([
            ("name", "  alice  "),
            ("note", "old"),
            ("temp", "x"),
        ]));
        tracker.set_field("note", "saving");
        let sent = tracker.begin_save();

        // Concurrent edits while save is in flight.
        tracker.set_field("note", "edited-again");
        tracker.set_field("extra", "new");

        // Server trimmed "name", accepted "note", and dropped "temp".
        let acked = BTreeMap::from([("name", "alice"), ("note", "saving")]);
        tracker.acknowledge_save(&sent, acked);

        assert_eq!(tracker.draft().get(&"name"), Some(&"alice"));
        assert_eq!(tracker.draft().get(&"note"), Some(&"edited-again"));
        assert_eq!(tracker.draft().get(&"temp"), None);
        assert_eq!(tracker.draft().get(&"extra"), Some(&"new"));

        let diff = tracker.diff();
        assert_eq!(diff.added, vec![&"extra"]);
        assert_eq!(diff.modified, vec![&"note"]);
        assert_eq!(diff.removed, [] as [&&str; 0]);
    }

    #[test]
    fn reports_reverted_field_as_dirty_when_server_acks_earlier_save() {
        let mut tracker = DirtyFieldTracker::new(BTreeMap::from([("k", 1)]));
        tracker.set_field("k", 2);
        let sent = tracker.begin_save();
        tracker.set_field("k", 1);
        tracker.acknowledge_save(&sent, sent.clone());
        assert_eq!(tracker.diff().modified, vec![&"k"]);
        assert_eq!(tracker.acknowledged().get(&"k"), Some(&2));
        assert_eq!(tracker.draft().get(&"k"), Some(&1));
    }
}
