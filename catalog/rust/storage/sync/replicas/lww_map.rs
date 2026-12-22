//! A last-writer-wins map CRDT: per key, the highest stamp decides the value.

use std::cmp::Ordering;
use std::collections::HashMap;
use std::hash::Hash;

/// The winning write for one key; a `None` value is a tombstone.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LwwEntry<V, N> {
    /// The stored value, or `None` when this entry records a remove.
    pub value: Option<V>,
    /// The writer-supplied timestamp of this write.
    pub timestamp: u64,
    /// The node that made this write; it breaks equal-timestamp ties.
    pub node: N,
}

/// A replicated map where each key independently keeps its latest-stamped write.
///
/// Writes are ordered by the pair `(timestamp, node)` compared
/// lexicographically, so concurrent writes at the same timestamp resolve to
/// the higher node on every replica. A write whose stamp is exactly equal to
/// the stored stamp never replaces it: the caller must make stamps unique per
/// node (for example a wall timestamp that never repeats, or a per-node
/// counter folded into the timestamp), because two different values under one
/// stamp cannot converge by exchanging this state alone.
///
/// Removes write tombstones stamped like any other write, including for keys
/// this replica never saw, so an older concurrent put cannot resurrect the
/// key after a merge. Tombstones are retained forever here; pruning them
/// safely needs a separate causal-stability decision.
///
/// ```
/// use app_components::lww_map::LwwMap;
/// let mut map = LwwMap::new();
/// assert!(map.put("k", 1, 10, "n1"));
/// assert!(!map.put("k", 0, 9, "n2"));
/// assert_eq!(map.get(&"k"), Some(&1));
/// ```
#[derive(Clone, Debug)]
pub struct LwwMap<K, V, N> {
    entries: HashMap<K, LwwEntry<V, N>>,
}

impl<K, V, N> Default for LwwMap<K, V, N> {
    fn default() -> Self {
        Self {
            entries: HashMap::new(),
        }
    }
}

impl<K: Eq + Hash + Clone, V: Clone, N: Ord + Clone> LwwMap<K, V, N> {
    /// Creates an empty map.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Records a put stamped `(timestamp, node)`, returning whether it applied.
    ///
    /// The put applies when there is no entry for `key`, or its stamp is
    /// strictly greater than the stored one. An equal stamp is ignored.
    pub fn put(&mut self, key: K, value: V, timestamp: u64, node: N) -> bool {
        self.write(key, Some(value), timestamp, node)
    }

    /// Records a remove stamped `(timestamp, node)`, returning whether it applied.
    ///
    /// The remove applies under the same rule as a put and writes a tombstone
    /// even for an absent key, so the removal can outrank older puts on merge.
    pub fn remove(&mut self, key: K, timestamp: u64, node: N) -> bool {
        self.write(key, None, timestamp, node)
    }

    /// Applies one stamped write when it outranks the stored entry.
    fn write(&mut self, key: K, value: Option<V>, timestamp: u64, node: N) -> bool {
        if let Some(existing) = self.entries.get(&key)
            && !stamp_is_greater(timestamp, &node, existing)
        {
            return false;
        }
        self.entries.insert(
            key,
            LwwEntry {
                value,
                timestamp,
                node,
            },
        );
        true
    }

    /// Returns the live value for `key`, or `None` when absent or tombstoned.
    #[must_use]
    pub fn get(&self, key: &K) -> Option<&V> {
        self.entries.get(key).and_then(|entry| entry.value.as_ref())
    }

    /// Returns the stored entry for `key`, including tombstones and stamps.
    #[must_use]
    pub fn entry(&self, key: &K) -> Option<&LwwEntry<V, N>> {
        self.entries.get(key)
    }

    /// Returns whether `key` currently has a live value.
    #[must_use]
    pub fn contains_key(&self, key: &K) -> bool {
        self.get(key).is_some()
    }

    /// Iterates the live key-value pairs, in unspecified order.
    pub fn entries(&self) -> impl Iterator<Item = (&K, &V)> {
        self.entries
            .iter()
            .filter_map(|(key, entry)| entry.value.as_ref().map(|value| (key, value)))
    }

    /// Returns the number of keys with a live value.
    #[must_use]
    pub fn len(&self) -> usize {
        self.entries
            .values()
            .filter(|entry| entry.value.is_some())
            .count()
    }

    /// Returns whether no keys have a live value.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Returns how many tombstoned keys are retained.
    #[must_use]
    pub fn tombstone_count(&self) -> usize {
        self.entries
            .values()
            .filter(|entry| entry.value.is_none())
            .count()
    }

    /// Merges `other` into this map, returning how many keys changed.
    ///
    /// Per key the greater stamp wins and an equal stamp keeps the local
    /// entry, which makes merge idempotent; replicas that make stamps unique
    /// per node converge regardless of merge order.
    pub fn merge(&mut self, other: &Self) -> usize {
        let mut changed = 0_usize;
        for (key, incoming) in &other.entries {
            let applies = match self.entries.get(key) {
                None => true,
                Some(existing) => stamp_is_greater(incoming.timestamp, &incoming.node, existing),
            };
            if applies {
                self.entries.insert(key.clone(), incoming.clone());
                changed = changed.saturating_add(1);
            }
        }
        changed
    }
}

/// Returns whether `(timestamp, node)` strictly outranks an entry's stamp.
fn stamp_is_greater<V, N: Ord>(timestamp: u64, node: &N, existing: &LwwEntry<V, N>) -> bool {
    match timestamp.cmp(&existing.timestamp) {
        Ordering::Greater => true,
        Ordering::Less => false,
        Ordering::Equal => node > &existing.node,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn newer_put_wins_and_older_put_is_ignored() {
        let mut map = LwwMap::new();
        assert!(map.is_empty());
        assert!(map.put("k", 1, 10, "n1"));
        assert!(!map.put("k", 0, 9, "n2"));
        assert!(map.put("k", 2, 11, "n1"));
        assert_eq!(map.get(&"k"), Some(&2));
        assert!(map.contains_key(&"k"));
        assert_eq!(map.len(), 1);
        let entry = map.entry(&"k").expect("stored entry");
        assert_eq!(entry.timestamp, 11);
        assert_eq!(entry.node, "n1");
    }

    #[test]
    fn equal_timestamps_resolve_by_node_order_and_exact_stamps_keep_first() {
        let mut map = LwwMap::new();
        assert!(map.put("k", 1, 5, "n1"));
        assert!(map.put("k", 2, 5, "n2"));
        assert_eq!(map.get(&"k"), Some(&2));
        assert!(!map.put("k", 3, 5, "n2"));
        assert!(!map.put("k", 4, 5, "n0"));
        assert_eq!(map.get(&"k"), Some(&2));
        assert!(map.remove("k", 5, "n3"));
        assert_eq!(map.get(&"k"), None);
    }

    #[test]
    fn remove_tombstones_and_outranks_older_puts_but_not_newer_ones() {
        let mut map = LwwMap::new();
        assert!(map.remove("absent", 10, "n1"));
        assert_eq!(map.tombstone_count(), 1);
        assert!(!map.put("absent", 1, 9, "n9"));
        assert_eq!(map.get(&"absent"), None);
        assert!(map.put("absent", 2, 11, "n1"));
        assert_eq!(map.get(&"absent"), Some(&2));
        assert_eq!(map.tombstone_count(), 0);
        assert!(!map.remove("absent", 11, "n0"));
        assert!(map.contains_key(&"absent"));
    }

    #[test]
    fn entries_and_len_count_only_live_keys() {
        let mut map = LwwMap::new();
        map.put("a", 1, 1, "n1");
        map.put("b", 2, 1, "n1");
        map.put("c", 3, 1, "n1");
        map.remove("b", 2, "n1");
        assert_eq!(map.len(), 2);
        let mut live: Vec<(&&str, &i32)> = map.entries().collect();
        live.sort_unstable();
        assert_eq!(live, [(&"a", &1), (&"c", &3)]);
        assert!(!map.is_empty());
        map.remove("a", 2, "n1");
        map.remove("c", 2, "n1");
        assert!(map.is_empty());
        assert_eq!(map.tombstone_count(), 3);
    }

    #[test]
    fn merge_takes_the_greater_stamp_per_key_and_counts_changes() {
        let mut left = LwwMap::new();
        left.put("a", 1, 10, "n1");
        left.put("b", 1, 5, "n1");
        let mut right = LwwMap::new();
        right.put("a", 2, 9, "n9");
        right.put("b", 2, 6, "n1");
        right.remove("c", 3, "n1");
        assert_eq!(left.merge(&right), 2);
        assert_eq!(left.get(&"a"), Some(&1));
        assert_eq!(left.get(&"b"), Some(&2));
        assert_eq!(left.get(&"c"), None);
        assert_eq!(left.tombstone_count(), 1);
        assert_eq!(left.merge(&right), 0);
    }

    #[test]
    fn replicas_converge_when_merged_in_opposite_orders() {
        let mut one = LwwMap::new();
        one.put("a", 1, 10, "n1");
        one.put("b", 1, 10, "n1");
        let mut two = LwwMap::new();
        two.put("a", 2, 10, "n2");
        two.remove("b", 11, "n1");
        let mut one_merged = one.clone();
        one_merged.merge(&two);
        let mut two_merged = two;
        two_merged.merge(&one);
        for map in [&one_merged, &two_merged] {
            assert_eq!(map.get(&"a"), Some(&2));
            assert_eq!(map.get(&"b"), None);
            assert_eq!(map.len(), 1);
        }
    }
}
