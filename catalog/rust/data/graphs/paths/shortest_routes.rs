//! All shortest route nodes.

use crate::dependency_fronts::dependency_fronts;
use std::collections::{BTreeMap, BTreeSet};

/// Find every node on any shortest directed route between two nodes.
/// Return ordered layers from start through destination. No layers for disconnected endpoints.
#[must_use]
pub fn shortest_routes<K: Ord + Copy>(
    edges: &BTreeMap<K, BTreeSet<K>>,
    start: K,
    end: K,
) -> Vec<BTreeSet<K>> {
    let mut layers = dependency_fronts(edges, [start]);
    let Some(distance) = layers.iter().position(|layer| layer.contains(&end)) else {
        return Vec::new();
    };
    layers.truncate(distance);
    let mut targets = BTreeSet::from([end]);
    for layer in layers.iter_mut().rev() {
        layer.retain(|node| {
            edges
                .get(node)
                .is_some_and(|out| !out.is_disjoint(&targets))
        });
        targets = layer.clone();
    }
    layers.push(BTreeSet::from([end]));
    layers
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retains_parallel_shortest_branches_but_excludes_dead_ends() {
        let edges = BTreeMap::from([
            (1, BTreeSet::from([2, 3, 4])),
            (2, BTreeSet::from([1, 5])),
            (3, BTreeSet::from([5])),
        ]);
        assert_eq!(
            shortest_routes(&edges, 1, 5),
            [
                BTreeSet::from([1]),
                BTreeSet::from([2, 3]),
                BTreeSet::from([5])
            ]
        );
    }

    #[test]
    fn a_trivial_path_differs_from_unreachable_endpoints() {
        assert_eq!(
            shortest_routes(&BTreeMap::new(), 1, 1),
            [BTreeSet::from([1])]
        );
        assert_eq!(
            shortest_routes(&BTreeMap::new(), 1, 2),
            Vec::<BTreeSet<i32>>::new()
        );
    }
}
