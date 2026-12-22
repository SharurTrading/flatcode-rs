//! A positive-negative counter (PN-Counter) CRDT with per-node tallies.

use std::collections::HashMap;
use std::hash::Hash;

/// A counter that supports increments and decrements across replicas.
///
/// Each node owns one increment tally and one decrement tally and only ever increases
/// its own tallies. Merge takes the per-node maximum of each tally, which is
/// commutative and idempotent, so replicas converge. The value is the sum of all
/// increment tallies minus the sum of all decrement tallies, computed in `i128` so
/// realistic tally sums cannot overflow.
#[derive(Clone, Debug)]
pub struct PnCounter<N> {
    increments: HashMap<N, u64>,
    decrements: HashMap<N, u64>,
}

impl<N> Default for PnCounter<N> {
    fn default() -> Self {
        Self {
            increments: HashMap::new(),
            decrements: HashMap::new(),
        }
    }
}

impl<N: Eq + Hash + Clone> PnCounter<N> {
    /// Creates a counter at zero with no node tallies.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds `by` to a node's increment tally. A zero `by` is a no-op and creates no entry.
    pub fn increment(&mut self, node: N, by: u64) {
        add_to(&mut self.increments, node, by);
    }

    /// Adds `by` to a node's decrement tally. A zero `by` is a no-op and creates no entry.
    pub fn decrement(&mut self, node: N, by: u64) {
        add_to(&mut self.decrements, node, by);
    }

    /// Returns the current value: total increments minus total decrements.
    #[must_use]
    pub fn value(&self) -> i128 {
        let incremented: i128 = self
            .increments
            .values()
            .map(|&tally| i128::from(tally))
            .fold(0_i128, i128::saturating_add);
        let decremented: i128 = self
            .decrements
            .values()
            .map(|&tally| i128::from(tally))
            .fold(0_i128, i128::saturating_add);
        incremented.saturating_sub(decremented)
    }

    /// Merges `other` by taking the per-node maximum of each tally.
    pub fn merge(&mut self, other: &Self) {
        merge_max(&mut self.increments, &other.increments);
        merge_max(&mut self.decrements, &other.decrements);
    }

    /// Returns a node's `(increment, decrement)` tallies, `(0, 0)` when unknown.
    #[must_use]
    pub fn node_counts(&self, node: &N) -> (u64, u64) {
        (
            self.increments.get(node).copied().unwrap_or(0),
            self.decrements.get(node).copied().unwrap_or(0),
        )
    }
}

fn add_to<N: Eq + Hash>(tallies: &mut HashMap<N, u64>, node: N, by: u64) {
    if by == 0 {
        return;
    }
    let tally = tallies.entry(node).or_insert(0);
    *tally = tally.saturating_add(by);
}

fn merge_max<N: Eq + Hash + Clone>(tallies: &mut HashMap<N, u64>, other: &HashMap<N, u64>) {
    for (node, &tally) in other {
        let entry = tallies.entry(node.clone()).or_insert(0);
        *entry = (*entry).max(tally);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn single_node_arithmetic_nets_increments_and_decrements() {
        let mut counter = PnCounter::new();
        assert_eq!(counter.value(), 0);
        counter.increment("a", 5);
        counter.increment("a", 3);
        counter.decrement("a", 2);
        assert_eq!(counter.value(), 6);
        assert_eq!(counter.node_counts(&"a"), (8, 2));
        assert_eq!(counter.node_counts(&"unknown"), (0, 0));
    }

    #[test]
    fn value_can_go_negative() {
        let mut counter = PnCounter::new();
        counter.decrement("a", 4);
        counter.increment("b", 1);
        assert_eq!(counter.value(), -3);
    }

    #[test]
    fn zero_amounts_create_no_tally() {
        let mut counter = PnCounter::new();
        counter.increment("a", 0);
        counter.decrement("a", 0);
        assert_eq!(counter.node_counts(&"a"), (0, 0));
        let mut other = PnCounter::new();
        other.increment("a", 2);
        counter.merge(&other);
        assert_eq!(counter.value(), 2);
    }

    #[test]
    fn concurrent_updates_merge_to_the_same_value_in_both_orders() {
        let mut left = PnCounter::new();
        left.increment("a", 10);
        left.decrement("a", 1);
        let mut right = PnCounter::new();
        right.increment("b", 4);
        right.decrement("b", 6);
        let mut left_merged = left.clone();
        left_merged.merge(&right);
        let mut right_merged = right.clone();
        right_merged.merge(&left);
        assert_eq!(left_merged.value(), 7);
        assert_eq!(right_merged.value(), 7);
        assert_eq!(left_merged.node_counts(&"a"), (10, 1));
        assert_eq!(left_merged.node_counts(&"b"), (4, 6));
    }

    #[test]
    fn merge_is_idempotent_and_never_lowers_a_tally() {
        let mut newer = PnCounter::new();
        newer.increment("a", 9);
        let mut counter = PnCounter::new();
        counter.increment("a", 3);
        counter.merge(&newer);
        counter.merge(&newer);
        assert_eq!(counter.node_counts(&"a"), (9, 0));
        let mut stale = PnCounter::new();
        stale.increment("a", 1);
        counter.merge(&stale);
        assert_eq!(counter.value(), 9);
    }

    #[test]
    fn tallies_saturate_at_u64_max() {
        let mut counter = PnCounter::new();
        counter.increment("a", u64::MAX);
        counter.increment("a", u64::MAX);
        assert_eq!(counter.node_counts(&"a"), (u64::MAX, 0));
        assert_eq!(counter.value(), i128::from(u64::MAX));
    }
}
