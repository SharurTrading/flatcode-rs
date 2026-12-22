//! A grow-only set (G-Set) CRDT: elements are added and merged, never removed.

use std::collections::HashSet;
use std::hash::Hash;

/// A set that only grows; replicas converge by union.
///
/// Merge is set union, which is commutative, associative and idempotent, so replicas
/// that exchange merges in any order, any number of times, reach the same elements.
#[derive(Clone, Debug)]
pub struct GrowOnlySet<T> {
    elements: HashSet<T>,
}

impl<T> Default for GrowOnlySet<T> {
    fn default() -> Self {
        Self {
            elements: HashSet::new(),
        }
    }
}

impl<T: Eq + Hash + Clone> GrowOnlySet<T> {
    /// Creates an empty set.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds a value, returning whether it was newly added.
    pub fn insert(&mut self, value: T) -> bool {
        self.elements.insert(value)
    }

    /// Returns whether the value is present.
    #[must_use]
    pub fn contains(&self, value: &T) -> bool {
        self.elements.contains(value)
    }

    /// Returns the number of elements.
    #[must_use]
    pub fn len(&self) -> usize {
        self.elements.len()
    }

    /// Returns whether the set is empty.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.elements.is_empty()
    }

    /// Iterates over the elements in unspecified order.
    pub fn elements(&self) -> impl Iterator<Item = &T> {
        self.elements.iter()
    }

    /// Unions `other` into this set, returning how many elements were newly added.
    /// Merging the same state again adds nothing.
    pub fn merge(&mut self, other: &Self) -> usize {
        let before = self.elements.len();
        self.elements.extend(other.elements.iter().cloned());
        self.elements.len().saturating_sub(before)
    }

    /// Returns whether every element here is also in `other`.
    #[must_use]
    pub fn is_subset_of(&self, other: &Self) -> bool {
        self.elements
            .iter()
            .all(|value| other.elements.contains(value))
    }

    /// Consumes the set and returns its elements as a `HashSet`.
    #[must_use]
    pub fn into_elements(self) -> HashSet<T> {
        self.elements
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn set_of(values: &[i32]) -> GrowOnlySet<i32> {
        let mut set = GrowOnlySet::new();
        for &value in values {
            set.insert(value);
        }
        set
    }

    fn sorted(set: &GrowOnlySet<i32>) -> Vec<i32> {
        let mut values: Vec<i32> = set.elements().copied().collect();
        values.sort_unstable();
        values
    }

    #[test]
    fn insert_reports_new_and_duplicate_values() {
        let mut set = GrowOnlySet::new();
        assert!(set.is_empty());
        assert!(set.insert("a"));
        assert!(!set.insert("a"));
        assert!(set.insert("b"));
        assert_eq!(set.len(), 2);
        assert!(set.contains(&"a"));
        assert!(!set.contains(&"c"));
    }

    #[test]
    fn merge_adds_only_missing_elements_and_counts_them() {
        let mut left = set_of(&[1, 2, 3]);
        let right = set_of(&[3, 4]);
        assert_eq!(left.merge(&right), 1);
        assert_eq!(sorted(&left), [1, 2, 3, 4]);
    }

    #[test]
    fn merge_is_commutative_on_concrete_sets() {
        let mut left_first = set_of(&[1, 2]);
        left_first.merge(&set_of(&[2, 3]));
        let mut right_first = set_of(&[2, 3]);
        right_first.merge(&set_of(&[1, 2]));
        assert_eq!(sorted(&left_first), [1, 2, 3]);
        assert_eq!(sorted(&left_first), sorted(&right_first));
    }

    #[test]
    fn re_merging_the_same_state_adds_nothing() {
        let mut set = set_of(&[5, 6]);
        let other = set_of(&[6, 7]);
        assert_eq!(set.merge(&other), 1);
        assert_eq!(set.merge(&other), 0);
        assert_eq!(set.merge(&set_of(&[5, 6, 7])), 0);
        assert_eq!(set.len(), 3);
    }

    #[test]
    fn subset_relations_follow_the_elements() {
        let small = set_of(&[1, 2]);
        let big = set_of(&[1, 2, 3]);
        assert!(small.is_subset_of(&big));
        assert!(!big.is_subset_of(&small));
        assert!(small.is_subset_of(&small));
        assert!(GrowOnlySet::<i32>::new().is_subset_of(&big));
        assert!(!set_of(&[9]).is_subset_of(&big));
    }

    #[test]
    fn into_elements_returns_the_underlying_set() {
        let elements = set_of(&[4, 8, 15]).into_elements();
        assert_eq!(elements, HashSet::from([4, 8, 15]));
    }
}
