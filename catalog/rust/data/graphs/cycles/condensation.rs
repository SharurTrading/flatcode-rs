//! Condensed dependency graph.

use crate::strong_components::strong_components;
use std::collections::{BTreeMap, BTreeSet};
/// Collapse mutually dependent nodes into a directed acyclic graph of groups.
/// Each group is named by its least member. Retain target-only groups and deduplicate edges.
#[must_use]
pub fn condensation<K: Ord + Copy>(edges: &BTreeMap<K, BTreeSet<K>>) -> BTreeMap<K, BTreeSet<K>> {
    let mut owner = BTreeMap::new();
    let mut result = BTreeMap::<K, BTreeSet<K>>::new();
    for group in strong_components(edges) {
        if let Some(&root) = group.first() {
            result.entry(root).or_default();
            owner.extend(group.into_iter().map(|node| (node, root)));
        }
    }
    for (node, next) in edges {
        let from = owner[node];
        result
            .entry(from)
            .or_default()
            .extend(next.iter().map(|v| owner[v]).filter(|v| *v != from));
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn removes_internal_edges_and_collapses_parallel_edges() {
        let graph = BTreeMap::from([
            (2, BTreeSet::from([1, 3])),
            (1, BTreeSet::from([2, 3])),
            (4, BTreeSet::from([4])),
        ]);
        assert_eq!(
            condensation(&graph),
            BTreeMap::from([
                (1, BTreeSet::from([3])),
                (3, BTreeSet::new()),
                (4, BTreeSet::new())
            ])
        );
    }

    #[test]
    fn an_empty_graph_has_no_components() {
        assert_eq!(condensation::<i32>(&BTreeMap::new()), BTreeMap::new());
    }
}
