//! Directed path corridor.

use crate::{reachable_nodes::reachable_nodes, reverse_dependencies::reverse_dependencies};
use std::collections::{BTreeMap, BTreeSet};
/// Find every node reachable from a start that can also reach a destination.
/// Includes endpoints and detours on cycles. Walks may revisit nodes.
#[must_use]
pub fn path_corridor<K: Ord + Copy>(
    edges: &BTreeMap<K, BTreeSet<K>>,
    sources: impl IntoIterator<Item = K>,
    sinks: impl IntoIterator<Item = K>,
) -> BTreeSet<K> {
    let from = reachable_nodes(edges, sources);
    let to = reachable_nodes(&reverse_dependencies(edges), sinks);
    from.intersection(&to).copied().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retains_returning_detours_but_removes_unreachable_branches() {
        let graph = BTreeMap::from([
            (1, BTreeSet::from([2, 3])),
            (2, BTreeSet::from([1, 4])),
            (5, BTreeSet::from([4])),
        ]);
        assert_eq!(path_corridor(&graph, [1], [4]), BTreeSet::from([1, 2, 4]));
    }

    #[test]
    fn empty_sources_cannot_reach_even_an_isolated_target() {
        assert_eq!(path_corridor(&BTreeMap::new(), [], [3]), BTreeSet::new());
    }
}
