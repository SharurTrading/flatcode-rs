//! Reachable graph nodes.

use std::collections::{BTreeMap, BTreeSet};

/// Returns all nodes reachable from the seeds, even seeds absent from the adjacency map.
#[must_use]
pub fn reachable_nodes<K: Ord + Copy>(
    edges: &BTreeMap<K, BTreeSet<K>>,
    seeds: impl IntoIterator<Item = K>,
) -> BTreeSet<K> {
    let mut stack: Vec<_> = seeds.into_iter().collect();
    let mut seen = BTreeSet::new();
    while let Some(node) = stack.pop() {
        if seen.insert(node)
            && let Some(next) = edges.get(&node)
        {
            stack.extend(next);
        }
    }
    seen
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn finds_reachable_nodes_in_cycles_and_preserves_unknown_roots() {
        let edges = BTreeMap::from([
            (1, BTreeSet::new()),
            (2, BTreeSet::from([1])),
            (3, BTreeSet::from([1])),
            (4, BTreeSet::from([2, 3])),
            (5, BTreeSet::new()),
        ]);

        let mut cycle = edges;
        cycle.insert(1, BTreeSet::from([4]));
        assert_eq!(
            reachable_nodes(&cycle, [2, 9]),
            BTreeSet::from([1, 2, 3, 4, 9])
        );
    }

    #[test]
    fn no_roots_have_no_reachable_nodes() {
        let edges = BTreeMap::from([
            (1, BTreeSet::new()),
            (2, BTreeSet::from([1])),
            (3, BTreeSet::from([1])),
            (4, BTreeSet::from([2, 3])),
            (5, BTreeSet::new()),
        ]);

        let mut cycle = edges;
        cycle.insert(1, BTreeSet::from([4]));
        assert!(reachable_nodes(&cycle, []).is_empty());
    }
}
