//! Independent graph partitions.

use std::collections::{BTreeMap, BTreeSet};

use crate::{reachable_nodes::reachable_nodes, reverse_dependencies::reverse_dependencies};
/// Returns disjoint components ordered by smallest member, ignoring edge direction.
#[must_use]
pub fn connected_islands<K: Ord + Copy>(links: &BTreeMap<K, BTreeSet<K>>) -> Vec<BTreeSet<K>> {
    let mut edges = reverse_dependencies(links);
    for (&node, neighbors) in links {
        edges.entry(node).or_default().extend(neighbors);
    }
    let mut remaining: BTreeSet<_> = edges.keys().copied().collect();
    let mut islands = Vec::new();
    while let Some(seed) = remaining.pop_first() {
        let island = reachable_nodes(&edges, [seed]);
        for node in &island {
            remaining.remove(node);
        }
        islands.push(island);
    }
    islands
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn finds_connected_components_including_isolated_nodes() {
        let edges = BTreeMap::from([
            (1, BTreeSet::new()),
            (2, BTreeSet::from([1])),
            (3, BTreeSet::from([1])),
            (4, BTreeSet::from([2, 3])),
            (5, BTreeSet::new()),
        ]);

        assert_eq!(
            connected_islands(&edges),
            vec![BTreeSet::from([1, 2, 3, 4]), BTreeSet::from([5])]
        );
    }

    #[test]
    fn empty_graph_has_no_components() {
        assert_eq!(
            connected_islands::<i32>(&BTreeMap::new()),
            Vec::<BTreeSet<i32>>::new()
        );
    }
}
