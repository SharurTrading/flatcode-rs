//! Smooth weighted round-robin node selection.

use std::fmt;

/// Why a node was not added; preserves the rejected node key.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AddNodeError<K> {
    /// A node with this key is already present.
    Duplicate(K),
    /// The weight was zero, so the node could never be selected fairly.
    ZeroWeight(K),
}

impl<K> AddNodeError<K> {
    /// Recovers the rejected node key.
    pub fn into_node(self) -> K {
        match self {
            Self::Duplicate(node) | Self::ZeroWeight(node) => node,
        }
    }
}

impl<K: fmt::Debug> fmt::Display for AddNodeError<K> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Duplicate(_) => formatter.write_str("node is already present"),
            Self::ZeroWeight(_) => formatter.write_str("node weight must be positive"),
        }
    }
}

impl<K: fmt::Debug> std::error::Error for AddNodeError<K> {}

#[derive(Debug)]
struct Node<K> {
    key: K,
    weight: u32,
    current: i64,
}

/// Smooth weighted round-robin over a set of weighted nodes.
///
/// On each pick every node's current score grows by its weight, the
/// highest score wins (ties go to the earliest added node), and the
/// winner's score drops by the total weight. Over any `total_weight`
/// consecutive picks each node wins exactly its weight in times, spread
/// evenly instead of clumped. Scores saturate rather than wrap.
#[derive(Debug)]
pub struct WeightedRoundRobin<K: Eq + Clone> {
    nodes: Vec<Node<K>>,
}

impl<K: Eq + Clone> Default for WeightedRoundRobin<K> {
    fn default() -> Self {
        Self::new()
    }
}

impl<K: Eq + Clone> WeightedRoundRobin<K> {
    /// Creates a selector with no nodes.
    #[must_use]
    pub fn new() -> Self {
        Self { nodes: Vec::new() }
    }

    /// Adds a node with a positive weight.
    ///
    /// # Errors
    /// Returns the key unchanged in [`AddNodeError::Duplicate`] when the
    /// key is already present, or in [`AddNodeError::ZeroWeight`] when
    /// `weight` is zero.
    pub fn add(&mut self, node: K, weight: u32) -> Result<(), AddNodeError<K>> {
        if weight == 0 {
            return Err(AddNodeError::ZeroWeight(node));
        }
        if self.nodes.iter().any(|existing| existing.key == node) {
            return Err(AddNodeError::Duplicate(node));
        }
        self.nodes.push(Node {
            key: node,
            weight,
            current: 0,
        });
        Ok(())
    }

    /// Removes a node, returning whether it was present.
    ///
    /// Remaining nodes keep their current scores.
    pub fn remove(&mut self, node: &K) -> bool {
        match self.nodes.iter().position(|existing| &existing.key == node) {
            Some(index) => {
                self.nodes.remove(index);
                true
            }
            None => false,
        }
    }

    /// Returns the next node to use, or `None` when no nodes exist.
    // Returning a reference into the selector rules out `Iterator::next`.
    #[allow(clippy::should_implement_trait)]
    pub fn next(&mut self) -> Option<&K> {
        if self.nodes.is_empty() {
            return None;
        }
        let total = i64::try_from(self.total_weight()).unwrap_or(i64::MAX);
        let mut best_index = 0_usize;
        let mut best_current = i64::MIN;
        for (index, node) in self.nodes.iter_mut().enumerate() {
            node.current = node.current.saturating_add(i64::from(node.weight));
            if node.current > best_current {
                best_current = node.current;
                best_index = index;
            }
        }
        let picked = self.nodes.get_mut(best_index)?;
        picked.current = picked.current.saturating_sub(total);
        self.nodes.get(best_index).map(|node| &node.key)
    }

    /// Returns the sum of every node's weight.
    #[must_use]
    pub fn total_weight(&self) -> u64 {
        self.nodes.iter().fold(0_u64, |sum, node| {
            sum.saturating_add(u64::from(node.weight))
        })
    }

    /// Returns the number of nodes.
    #[must_use]
    pub fn len(&self) -> usize {
        self.nodes.len()
    }

    /// Returns whether no nodes exist.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }

    /// Returns whether a node key is present.
    #[must_use]
    pub fn contains(&self, node: &K) -> bool {
        self.nodes.iter().any(|existing| &existing.key == node)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_selector_yields_nothing() {
        let mut selector: WeightedRoundRobin<&str> = WeightedRoundRobin::new();
        assert_eq!(selector.next(), None);
        assert!(selector.is_empty());
        assert_eq!(selector.total_weight(), 0);
    }

    #[test]
    fn duplicate_and_zero_weight_nodes_are_returned() {
        let mut selector = WeightedRoundRobin::new();
        selector.add("a", 1).expect("first add");
        assert_eq!(selector.add("a", 2), Err(AddNodeError::Duplicate("a")));
        let zero = selector.add("b", 0).expect_err("zero weight is rejected");
        assert_eq!(zero.into_node(), "b");
        assert_eq!(selector.len(), 1);
    }

    #[test]
    fn weights_two_and_one_pick_a_b_a() {
        // Scores start (0,0). Add weights: (2,1) pick a -> (-1,1);
        // add: (1,2) pick b -> (1,-1); add: (3,0) pick a.
        let mut selector = WeightedRoundRobin::new();
        selector.add("a", 2).expect("add a");
        selector.add("b", 1).expect("add b");
        assert_eq!(picks(&mut selector, 3), vec!["a", "b", "a"]);
        assert_eq!(selector.total_weight(), 3);
    }

    #[test]
    fn heavy_node_wins_five_of_first_seven_and_starts() {
        let mut selector = WeightedRoundRobin::new();
        selector.add("heavy", 5).expect("add heavy");
        selector.add("light1", 1).expect("add light1");
        selector.add("light2", 1).expect("add light2");
        let picked = picks(&mut selector, 7);
        assert_eq!(picked.first().copied(), Some("heavy"));
        assert_eq!(picked.iter().filter(|node| **node == "heavy").count(), 5);
        assert_eq!(picked.iter().filter(|node| **node == "light1").count(), 1);
        assert_eq!(picked.iter().filter(|node| **node == "light2").count(), 1);
    }

    #[test]
    fn equal_weights_cycle_in_insertion_order() {
        let mut selector = WeightedRoundRobin::new();
        selector.add("a", 1).expect("add a");
        selector.add("b", 1).expect("add b");
        selector.add("c", 1).expect("add c");
        assert_eq!(picks(&mut selector, 6), vec!["a", "b", "c", "a", "b", "c"]);
    }

    #[test]
    fn remove_drops_the_node_from_rotation() {
        let mut selector = WeightedRoundRobin::new();
        selector.add("a", 1).expect("add a");
        selector.add("b", 1).expect("add b");
        assert!(selector.remove(&"a"));
        assert!(!selector.remove(&"a"));
        assert!(!selector.contains(&"a"));
        assert_eq!(picks(&mut selector, 3), vec!["b", "b", "b"]);
        assert_eq!(selector.total_weight(), 1);
    }

    fn picks<'a>(selector: &mut WeightedRoundRobin<&'a str>, count: usize) -> Vec<&'a str> {
        let mut picked = Vec::with_capacity(count);
        for _ in 0..count {
            picked.push(selector.next().copied().expect("node present"));
        }
        picked
    }
}
