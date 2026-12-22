//! An observed-remove map CRDT: concurrent puts coexist, removes retire observed tags.

use std::cmp::Ordering;
use std::collections::{HashMap, HashSet};
use std::hash::Hash;

/// A replicated map where every put carries a unique tag and removes tombstone tags.
///
/// Each [`OrMap::put`] stores its value under a tag `(node, counter)`; tags
/// are globally unique by caller contract, so one tag never names two puts,
/// and counters should increase per node. Concurrent puts to the same key
/// stay live together as multiple values.
///
/// [`OrMap::remove_key`] tombstones every tag currently live for the key, so
/// a concurrent put this replica has not observed survives the remove once
/// merged. Merging unions live tags and tombstones, with the tombstone
/// winning for the same tag, which makes merge commutative, associative and
/// idempotent. Tombstones are retained forever here.
///
/// ```
/// use app_components::or_map::OrMap;
/// let mut map = OrMap::new();
/// assert!(map.put("k", 1, "n1", 1));
/// assert!(map.put("k", 2, "n2", 1));
/// assert_eq!(map.get(&"k").len(), 2);
/// assert_eq!(map.remove_key(&"k"), 2);
/// assert_eq!(map.get(&"k"), Vec::<&i32>::new());
/// ```
#[derive(Clone, Debug)]
pub struct OrMap<K, V, N> {
    live_tags: HashMap<(N, u64), (K, V)>,
    tombstones: HashSet<(N, u64)>,
}

impl<K, V, N> Default for OrMap<K, V, N> {
    fn default() -> Self {
        Self {
            live_tags: HashMap::new(),
            tombstones: HashSet::new(),
        }
    }
}

impl<K: Eq + Hash + Clone, V: Clone, N: Eq + Hash + Clone + Ord> OrMap<K, V, N> {
    /// Creates an empty map.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Stores `value` for `key` under tag `(node, counter)`, returning whether new.
    ///
    /// Returns `false` without changing anything when the tag is already live
    /// or tombstoned; tags must be globally fresh per put.
    pub fn put(&mut self, key: K, value: V, node: N, counter: u64) -> bool {
        let tag = (node, counter);
        if self.tombstones.contains(&tag) || self.live_tags.contains_key(&tag) {
            return false;
        }
        self.live_tags.insert(tag, (key, value));
        true
    }

    /// Tombstones every live tag of `key`, returning how many were tombstoned.
    ///
    /// Tags for `key` added concurrently elsewhere and not yet observed here
    /// are unaffected and keep their values present after a merge.
    pub fn remove_key(&mut self, key: &K) -> usize {
        let tags: Vec<(N, u64)> = self
            .live_tags
            .iter()
            .filter(|(_, (tagged_key, _))| tagged_key == key)
            .map(|(tag, _)| tag.clone())
            .collect();
        let removed = tags.len();
        for tag in tags {
            self.live_tags.remove(&tag);
            self.tombstones.insert(tag);
        }
        removed
    }

    /// Returns every live value for `key`, in unspecified order.
    ///
    /// More than one value means concurrent puts that no remove has resolved.
    #[must_use]
    pub fn get(&self, key: &K) -> Vec<&V> {
        self.live_tags
            .values()
            .filter(|(tagged_key, _)| tagged_key == key)
            .map(|(_, value)| value)
            .collect()
    }

    /// Returns one deterministic live value for `key`: the put under the
    /// greatest tag ordered by `(counter, node)`, so replicas holding the
    /// same tags pick the same value.
    #[must_use]
    pub fn get_deterministic(&self, key: &K) -> Option<&V> {
        self.live_tags
            .iter()
            .filter(|(_, (tagged_key, _))| tagged_key == key)
            .max_by(|(tag_a, _), (tag_b, _)| compare_tags(tag_a, tag_b))
            .map(|(_, (_, value))| value)
    }

    /// Returns whether `key` has at least one live value.
    #[must_use]
    pub fn contains_key(&self, key: &K) -> bool {
        self.live_tags
            .values()
            .any(|(tagged_key, _)| tagged_key == key)
    }

    /// Returns each key with a live value once, in unspecified order.
    #[must_use]
    pub fn keys(&self) -> Vec<&K> {
        let mut seen = HashSet::new();
        self.live_tags
            .values()
            .map(|(key, _)| key)
            .filter(|key| seen.insert(*key))
            .collect()
    }

    /// Returns the number of keys with at least one live value.
    #[must_use]
    pub fn len(&self) -> usize {
        self.keys().len()
    }

    /// Returns whether no keys have a live value.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.live_tags.is_empty()
    }

    /// Returns how many tags have been tombstoned.
    #[must_use]
    pub fn tombstone_count(&self) -> usize {
        self.tombstones.len()
    }

    /// Merges `other` into this map.
    ///
    /// Tombstones union first, retiring matching live tags on either side;
    /// surviving live tags then union, keeping the local value if a tag is
    /// somehow present on both sides.
    pub fn merge(&mut self, other: &Self) {
        for tag in &other.tombstones {
            self.live_tags.remove(tag);
            self.tombstones.insert(tag.clone());
        }
        for (tag, keyed_value) in &other.live_tags {
            if !self.tombstones.contains(tag) {
                self.live_tags
                    .entry(tag.clone())
                    .or_insert_with(|| keyed_value.clone());
            }
        }
    }
}

/// Orders tags by counter first, then node, for deterministic resolution.
fn compare_tags<N: Ord>(tag_a: &(N, u64), tag_b: &(N, u64)) -> Ordering {
    tag_a.1.cmp(&tag_b.1).then_with(|| tag_a.0.cmp(&tag_b.0))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn concurrent_puts_to_one_key_stay_live_together() {
        let mut map = OrMap::new();
        assert!(map.is_empty());
        assert!(map.put("k", 1, "n1", 1));
        assert!(map.put("k", 2, "n2", 1));
        assert!(map.put("j", 9, "n1", 2));
        let mut values = map.get(&"k");
        values.sort_unstable();
        assert_eq!(values, [&1, &2]);
        assert_eq!(map.get(&"j"), [&9]);
        assert!(map.contains_key(&"k"));
        assert!(!map.contains_key(&"missing"));
        assert_eq!(map.len(), 2);
    }

    #[test]
    fn duplicate_and_tombstoned_tags_cannot_be_reused() {
        let mut map = OrMap::new();
        assert!(map.put("k", 1, "n1", 1));
        assert!(!map.put("k", 8, "n1", 1));
        assert!(!map.put("other", 8, "n1", 1));
        assert_eq!(map.remove_key(&"k"), 1);
        assert!(!map.put("k", 1, "n1", 1));
        assert!(map.put("k", 3, "n1", 2));
        assert_eq!(map.get(&"k"), [&3]);
        assert_eq!(map.tombstone_count(), 1);
    }

    #[test]
    fn remove_key_tombstones_only_that_keys_tags() {
        let mut map: OrMap<&str, i32, &str> = OrMap::default();
        assert_eq!(map.remove_key(&"missing"), 0);
        map.put("k", 1, "n1", 1);
        map.put("k", 2, "n2", 1);
        map.put("j", 3, "n1", 2);
        assert_eq!(map.remove_key(&"k"), 2);
        assert_eq!(map.get(&"k"), Vec::<&i32>::new());
        assert_eq!(map.get(&"j"), [&3]);
        assert_eq!(map.len(), 1);
        assert_eq!(map.remove_key(&"j"), 1);
        assert!(map.is_empty());
        assert_eq!(map.tombstone_count(), 3);
    }

    #[test]
    fn deterministic_value_comes_from_the_greatest_counter_then_node_tag() {
        let mut map = OrMap::new();
        assert_eq!(map.get_deterministic(&"k"), None);
        map.put("k", 10, "n2", 1);
        map.put("k", 20, "n1", 2);
        map.put("k", 30, "n3", 2);
        map.put("j", 99, "n9", 99);
        assert_eq!(map.get_deterministic(&"k"), Some(&30));
        map.put("k", 40, "n0", 3);
        assert_eq!(map.get_deterministic(&"k"), Some(&40));
        assert_eq!(map.get_deterministic(&"j"), Some(&99));
    }

    #[test]
    fn concurrent_put_survives_a_remove_that_never_observed_it() {
        let mut left = OrMap::new();
        left.put("k", 1, "n1", 1);
        let mut right = OrMap::new();
        right.merge(&left);
        assert_eq!(right.remove_key(&"k"), 1);
        left.put("k", 2, "n1", 2);
        right.merge(&left);
        left.merge(&right);
        assert_eq!(right.get(&"k"), [&2]);
        assert_eq!(left.get(&"k"), [&2]);
        assert_eq!(left.tombstone_count(), 1);
    }

    #[test]
    fn merges_in_both_orders_converge_and_keys_are_live_only() {
        let mut one = OrMap::new();
        one.put("a", 1, "n1", 1);
        one.put("b", 1, "n1", 2);
        assert_eq!(one.remove_key(&"b"), 1);
        let mut two = OrMap::new();
        two.put("b", 2, "n1", 2);
        two.put("c", 3, "n2", 1);

        let mut one_first = one.clone();
        one_first.merge(&two);
        let mut two_first = two;
        two_first.merge(&one);
        for map in [&one_first, &two_first] {
            assert_eq!(map.get(&"a"), [&1]);
            assert_eq!(map.get(&"b"), Vec::<&i32>::new());
            assert_eq!(map.get(&"c"), [&3]);
            let mut keys = map.keys();
            keys.sort_unstable();
            assert_eq!(keys, [&"a", &"c"]);
            assert_eq!(map.len(), 2);
        }
        let before = one_first.get(&"a").len();
        one_first.merge(&two_first);
        assert_eq!(one_first.get(&"a").len(), before);
    }
}
