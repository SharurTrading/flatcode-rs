//! A chain of map snapshots stored as a base plus per-step deltas.

use std::collections::HashMap;
use std::hash::Hash;

/// The changes between two consecutive snapshots: each entry is a key
/// and its new value, with `None` marking a deletion. Entry order is
/// unspecified; a key appears at most once per delta.
pub type Delta<K, V> = Vec<(K, Option<V>)>;

/// Versioned map history kept as a full base snapshot plus small deltas.
///
/// A chain stores one complete map and, for each later snapshot, only
/// the entries that changed, so keeping many versions costs the size of
/// their differences instead of a full map each. The byte-record
/// `snapshot_diff` in this folder diffs `BTreeMap<Vec<u8>, Vec<u8>>`
/// into that component's mutation type, which does not cover a generic
/// map, so the diff here is computed directly over `HashMap` and kept
/// as key/value entries.
///
/// Adding a snapshot first materializes the current map to diff
/// against, which is linear in the map size per snapshot; the saving
/// is in retained storage, not in diff time. [`IncrementalSnapshotChain::squash`]
/// folds the whole history back into a fresh base when old steps are
/// no longer worth keeping addressable. Steps are counted in deltas:
/// step 0 is the base, and step `delta_count()` is the newest snapshot.
///
/// ```
/// use app_components::incremental_snapshot::IncrementalSnapshotChain;
/// use std::collections::HashMap;
/// let mut chain = IncrementalSnapshotChain::new(HashMap::from([("a", 1)]));
/// chain.add_snapshot(&HashMap::from([("a", 2), ("b", 3)]));
/// assert_eq!(chain.snapshot_at(0), Some(HashMap::from([("a", 1)])));
/// assert_eq!(chain.materialize().get("a"), Some(&2));
/// ```
#[derive(Clone, Debug)]
pub struct IncrementalSnapshotChain<K, V> {
    base: HashMap<K, V>,
    deltas: Vec<Delta<K, V>>,
}

impl<K: Eq + Hash + Clone, V: Clone + PartialEq> IncrementalSnapshotChain<K, V> {
    /// Start a chain whose step-0 snapshot is `base`.
    #[must_use]
    pub fn new(base: HashMap<K, V>) -> Self {
        Self {
            base,
            deltas: Vec::new(),
        }
    }

    /// Record `next` as the newest snapshot, returning how many
    /// entries changed relative to the current newest snapshot.
    ///
    /// An unchanged snapshot still appends an (empty) delta step, so
    /// step numbering always matches the number of snapshots added.
    pub fn add_snapshot(&mut self, next: &HashMap<K, V>) -> usize {
        let current = self.materialize();
        let mut delta: Delta<K, V> = Vec::new();
        for (key, value) in next {
            if current.get(key) != Some(value) {
                delta.push((key.clone(), Some(value.clone())));
            }
        }
        for key in current.keys() {
            if !next.contains_key(key) {
                delta.push((key.clone(), None));
            }
        }
        let changed = delta.len();
        self.deltas.push(delta);
        changed
    }

    /// Rebuild the newest snapshot by applying the base and all deltas.
    #[must_use]
    pub fn materialize(&self) -> HashMap<K, V> {
        self.materialize_up_to(self.deltas.len())
    }

    /// Rebuild the snapshot after `step` deltas, where step 0 is the
    /// base; returns `None` when `step` exceeds the chain length.
    #[must_use]
    pub fn snapshot_at(&self, step: usize) -> Option<HashMap<K, V>> {
        if step > self.deltas.len() {
            return None;
        }
        Some(self.materialize_up_to(step))
    }

    /// Return the stored delta for the step that produced snapshot
    /// `step` (1-based: the first added snapshot is step 1).
    #[must_use]
    pub fn delta_at(&self, step: usize) -> Option<&Delta<K, V>> {
        self.deltas.get(step.checked_sub(1)?)
    }

    /// Return how many snapshot steps sit on top of the base.
    #[must_use]
    pub fn delta_count(&self) -> usize {
        self.deltas.len()
    }

    /// Return the total changed entries retained across all deltas.
    #[must_use]
    pub fn total_delta_entries(&self) -> usize {
        self.deltas
            .iter()
            .fold(0_usize, |total, delta| total.saturating_add(delta.len()))
    }

    /// Fold the newest snapshot into the base and drop every delta.
    ///
    /// History before the squash stops being addressable: afterwards
    /// step 0 is the former newest snapshot and the chain restarts.
    pub fn squash(&mut self) {
        self.base = self.materialize();
        self.deltas.clear();
    }

    /// Apply the base plus the first `steps` deltas into a fresh map.
    fn materialize_up_to(&self, steps: usize) -> HashMap<K, V> {
        let mut map = self.base.clone();
        for delta in self.deltas.iter().take(steps) {
            for (key, value) in delta {
                match value {
                    Some(value) => {
                        map.insert(key.clone(), value.clone());
                    }
                    None => {
                        map.remove(key);
                    }
                }
            }
        }
        map
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base_is_step_zero_and_materializes_without_deltas() {
        let chain = IncrementalSnapshotChain::new(map(&[("a", 1), ("b", 2)]));
        assert_eq!(chain.delta_count(), 0);
        assert_eq!(chain.total_delta_entries(), 0);
        assert_eq!(chain.materialize(), map(&[("a", 1), ("b", 2)]));
        assert_eq!(chain.snapshot_at(0), Some(map(&[("a", 1), ("b", 2)])));
        assert_eq!(chain.snapshot_at(1), None);
        assert_eq!(chain.delta_at(1), None);
    }

    #[test]
    fn add_snapshot_counts_inserts_updates_and_deletes() {
        let mut chain = IncrementalSnapshotChain::new(map(&[("a", 1), ("b", 2)]));
        let changed = chain.add_snapshot(&map(&[("a", 9), ("c", 3)]));
        assert_eq!(changed, 3);
        assert_eq!(chain.materialize(), map(&[("a", 9), ("c", 3)]));
        let delta = chain.delta_at(1).expect("first delta");
        assert_eq!(delta.len(), 3);
        assert!(delta.contains(&("a", Some(9))));
        assert!(delta.contains(&("b", None)));
        assert!(delta.contains(&("c", Some(3))));
    }

    #[test]
    fn unchanged_snapshot_adds_an_empty_step() {
        let mut chain = IncrementalSnapshotChain::new(map(&[("a", 1)]));
        assert_eq!(chain.add_snapshot(&map(&[("a", 1)])), 0);
        assert_eq!(chain.delta_count(), 1);
        assert_eq!(chain.delta_at(1), Some(&Vec::new()));
        assert_eq!(chain.snapshot_at(1), Some(map(&[("a", 1)])));
    }

    #[test]
    fn every_step_reconstructs_its_snapshot() {
        let mut chain = IncrementalSnapshotChain::new(map(&[("a", 1)]));
        chain.add_snapshot(&map(&[("a", 1), ("b", 2)]));
        chain.add_snapshot(&map(&[("b", 2), ("c", 3)]));
        chain.add_snapshot(&map(&[]));
        assert_eq!(chain.snapshot_at(0), Some(map(&[("a", 1)])));
        assert_eq!(chain.snapshot_at(1), Some(map(&[("a", 1), ("b", 2)])));
        assert_eq!(chain.snapshot_at(2), Some(map(&[("b", 2), ("c", 3)])));
        assert_eq!(chain.snapshot_at(3), Some(map(&[])));
        assert_eq!(chain.snapshot_at(4), None);
        assert_eq!(chain.materialize(), map(&[]));
        assert_eq!(chain.total_delta_entries(), 1 + 2 + 2);
    }

    #[test]
    fn squash_makes_the_newest_snapshot_the_base() {
        let mut chain = IncrementalSnapshotChain::new(map(&[("a", 1)]));
        chain.add_snapshot(&map(&[("a", 2), ("b", 3)]));
        chain.squash();
        assert_eq!(chain.delta_count(), 0);
        assert_eq!(chain.total_delta_entries(), 0);
        assert_eq!(chain.snapshot_at(0), Some(map(&[("a", 2), ("b", 3)])));
        assert_eq!(chain.materialize(), map(&[("a", 2), ("b", 3)]));
        assert_eq!(chain.add_snapshot(&map(&[("a", 2)])), 1);
        assert_eq!(chain.materialize(), map(&[("a", 2)]));
    }

    #[test]
    fn equal_values_are_not_re_recorded_as_changes() {
        let mut chain = IncrementalSnapshotChain::new(map(&[("a", 1), ("b", 2)]));
        // Only "b" changes value; "a" keeping 1 must not enter the delta.
        assert_eq!(chain.add_snapshot(&map(&[("a", 1), ("b", 5)])), 1);
        assert_eq!(chain.delta_at(1), Some(&vec![("b", Some(5))]));
    }

    fn map(entries: &[(&'static str, i64)]) -> HashMap<&'static str, i64> {
        entries.iter().copied().collect()
    }
}
