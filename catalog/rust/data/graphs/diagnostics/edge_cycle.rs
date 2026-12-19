//! Validate a prospective dependency.

use crate::shortest_chain::shortest_chain;
use std::collections::{BTreeMap, BTreeSet};
/// Explain whether adding a dependency would create a cycle through the new edge.
/// Return a closed path beginning with the proposed edge. Ignore unrelated cycles. Absent nodes have no inputs.
#[must_use]
pub fn edge_cycle<K: Ord + Copy>(
    edges: &BTreeMap<K, BTreeSet<K>>,
    task: K,
    input: K,
) -> Option<Vec<K>> {
    let path = shortest_chain(edges, input, task)?;
    Some(std::iter::once(task).chain(path).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn returns_an_explanation_without_changing_the_graph() {
        let graph = BTreeMap::from([(1, BTreeSet::from([2])), (2, BTreeSet::from([3]))]);
        assert_eq!(edge_cycle(&graph, 3, 1), Some(vec![3, 1, 2, 3]));
        assert_eq!(edge_cycle(&graph, 1, 3), None);
    }

    #[test]
    fn self_dependency_always_closes_a_cycle() {
        assert_eq!(edge_cycle(&BTreeMap::new(), 1, 1), Some(vec![1, 1]));
    }
}
