//! An observed-remove set (OR-Set) CRDT: a remove only retires tags it has observed.

use std::collections::{HashMap, HashSet};
use std::hash::Hash;

/// A set of values where each add carries a unique tag and removes tombstone tags.
///
/// Every [`ObservedRemoveSet::add`] tags a value with a `(node, counter)` pair;
/// the caller must supply a fresh tag per add, with counters strictly increasing
/// per node. A tag may only ever name one value: re-adding a live tag, or a tag
/// that was already tombstoned, is a no-op returning `false`.
///
/// [`ObservedRemoveSet::remove`] tombstones every tag currently live for a value,
/// so a concurrent add this replica has not observed survives the remove once
/// merged. Merging unions live tags and tombstones, with the tombstone winning
/// for the same tag, which makes merge commutative, associative and idempotent.
/// Tombstones are retained forever here; pruning them safely needs a separate
/// causal-stability decision.
///
/// ```
/// use app_components::observed_remove_set::ObservedRemoveSet;
/// let mut set = ObservedRemoveSet::new();
/// assert!(set.add("a", "node-1", 1));
/// assert!(set.contains(&"a"));
/// assert_eq!(set.remove(&"a"), 1);
/// assert!(!set.contains(&"a"));
/// ```
#[derive(Clone, Debug)]
pub struct ObservedRemoveSet<T, N> {
    live_tags: HashMap<(N, u64), T>,
    tombstones: HashSet<(N, u64)>,
}

impl<T, N> Default for ObservedRemoveSet<T, N> {
    fn default() -> Self {
        Self {
            live_tags: HashMap::new(),
            tombstones: HashSet::new(),
        }
    }
}

impl<T: Eq + Hash + Clone, N: Eq + Hash + Clone> ObservedRemoveSet<T, N> {
    /// Creates an empty set.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds `value` under tag `(node, counter)`, returning whether the tag was new.
    ///
    /// Returns `false` without changing anything when the tag is already live or
    /// was tombstoned; tags must be fresh per add (see the type documentation).
    pub fn add(&mut self, value: T, node: N, counter: u64) -> bool {
        let tag = (node, counter);
        if self.tombstones.contains(&tag) || self.live_tags.contains_key(&tag) {
            return false;
        }
        self.live_tags.insert(tag, value);
        true
    }

    /// Tombstones every live tag of `value`, returning how many were tombstoned.
    ///
    /// Tags for `value` added concurrently elsewhere and not yet observed here
    /// are unaffected and keep the value present after a merge.
    pub fn remove(&mut self, value: &T) -> usize {
        let tags: Vec<(N, u64)> = self
            .live_tags
            .iter()
            .filter(|(_, tagged)| *tagged == value)
            .map(|(tag, _)| tag.clone())
            .collect();
        let removed = tags.len();
        for tag in tags {
            self.live_tags.remove(&tag);
            self.tombstones.insert(tag);
        }
        removed
    }

    /// Returns whether any live tag carries `value`.
    #[must_use]
    pub fn contains(&self, value: &T) -> bool {
        self.live_tags.values().any(|tagged| tagged == value)
    }

    /// Returns each live value once, in unspecified order.
    #[must_use]
    pub fn elements(&self) -> Vec<&T> {
        let mut seen = HashSet::new();
        self.live_tags
            .values()
            .filter(|value| seen.insert(*value))
            .collect()
    }

    /// Returns the number of live values (not tags).
    #[must_use]
    pub fn len(&self) -> usize {
        self.elements().len()
    }

    /// Returns whether no values are live.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.live_tags.is_empty()
    }

    /// Returns how many tags have been tombstoned.
    #[must_use]
    pub fn tombstone_count(&self) -> usize {
        self.tombstones.len()
    }

    /// Merges `other` into this set.
    ///
    /// Tombstones union first, retiring any matching live tags on either side;
    /// surviving live tags then union. Replicas that exchange merges in any
    /// order converge on the same live values.
    pub fn merge(&mut self, other: &Self) {
        for tag in &other.tombstones {
            self.live_tags.remove(tag);
            self.tombstones.insert(tag.clone());
        }
        for (tag, value) in &other.live_tags {
            if !self.tombstones.contains(tag) {
                self.live_tags
                    .entry(tag.clone())
                    .or_insert_with(|| value.clone());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn add_makes_a_value_present_and_remove_retires_it() {
        let mut set = ObservedRemoveSet::new();
        assert!(set.is_empty());
        assert!(set.add("a", "n1", 1));
        assert!(set.add("b", "n1", 2));
        assert!(set.contains(&"a"));
        assert_eq!(set.len(), 2);
        assert_eq!(set.remove(&"a"), 1);
        assert!(!set.contains(&"a"));
        assert!(set.contains(&"b"));
        assert_eq!(sorted_elements(&set), ["b"]);
        assert_eq!(set.tombstone_count(), 1);
    }

    #[test]
    fn duplicate_and_tombstoned_tags_cannot_be_reused() {
        let mut set = ObservedRemoveSet::new();
        assert!(set.add("a", "n1", 1));
        assert!(!set.add("a", "n1", 1));
        assert!(!set.add("b", "n1", 1));
        assert_eq!(set.remove(&"a"), 1);
        assert!(!set.add("a", "n1", 1));
        assert!(set.add("a", "n1", 2));
        assert!(set.contains(&"a"));
    }

    #[test]
    fn removing_an_absent_value_tombstones_nothing() {
        let mut set: ObservedRemoveSet<&str, &str> = ObservedRemoveSet::default();
        assert_eq!(set.remove(&"missing"), 0);
        assert_eq!(set.tombstone_count(), 0);
        set.add("a", "n1", 1);
        assert_eq!(set.remove(&"missing"), 0);
        assert!(set.contains(&"a"));
    }

    #[test]
    fn multiple_tags_for_one_value_count_once_and_remove_together() {
        let mut set = ObservedRemoveSet::new();
        set.add("a", "n1", 1);
        set.add("a", "n2", 1);
        assert_eq!(set.len(), 1);
        assert_eq!(sorted_elements(&set), ["a"]);
        assert_eq!(set.remove(&"a"), 2);
        assert!(set.is_empty());
        assert_eq!(set.tombstone_count(), 2);
    }

    #[test]
    fn a_concurrent_add_survives_a_remove_that_never_observed_it() {
        let mut left = ObservedRemoveSet::new();
        left.add("a", "n1", 1);
        let mut right = ObservedRemoveSet::new();
        right.merge(&left);
        assert_eq!(right.remove(&"a"), 1);
        left.add("a", "n1", 2);
        right.merge(&left);
        left.merge(&right);
        assert!(right.contains(&"a"));
        assert!(left.contains(&"a"));
        assert_eq!(sorted_elements(&left), sorted_elements(&right));
    }

    #[test]
    fn merges_in_both_orders_converge() {
        let mut one = ObservedRemoveSet::new();
        one.add("a", "n1", 1);
        one.add("b", "n1", 2);
        assert_eq!(one.remove(&"b"), 1);
        let mut two = ObservedRemoveSet::new();
        two.add("b", "n1", 2);
        two.add("c", "n2", 1);

        let mut one_first = one.clone();
        one_first.merge(&two);
        let mut two_first = two;
        two_first.merge(&one);
        assert_eq!(sorted_elements(&one_first), ["a", "c"]);
        assert_eq!(sorted_elements(&one_first), sorted_elements(&two_first));
        assert_eq!(one_first.tombstone_count(), two_first.tombstone_count());

        let before = sorted_elements(&one_first);
        one_first.merge(&two_first);
        assert_eq!(sorted_elements(&one_first), before);
    }

    fn sorted_elements(set: &ObservedRemoveSet<&'static str, &'static str>) -> Vec<&'static str> {
        let mut values: Vec<&str> = set.elements().into_iter().copied().collect();
        values.sort_unstable();
        values
    }
}
