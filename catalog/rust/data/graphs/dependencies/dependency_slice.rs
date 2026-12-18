//! Selected dependency subgraph.

use std::collections::{BTreeMap, BTreeSet};

use crate::reachable_nodes::reachable_nodes;
/// Extracts exactly the reachable part of the graph.
///
/// # Errors
/// Returns all unknown roots and missing nodes reachable from them.
pub fn dependency_slice<K: Copy + Ord>(
    requires: &BTreeMap<K, BTreeSet<K>>,
    roots: impl IntoIterator<Item = K>,
) -> Result<BTreeMap<K, BTreeSet<K>>, BTreeSet<K>> {
    let nodes = reachable_nodes(requires, roots);
    let missing: BTreeSet<_> = nodes
        .iter()
        .copied()
        .filter(|node| !requires.contains_key(node))
        .collect();
    if !missing.is_empty() {
        return Err(missing);
    }
    Ok(requires
        .iter()
        .filter(|(id, _)| nodes.contains(id))
        .map(|(&id, inputs)| (id, inputs.clone()))
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn valid_slice_ignores_unreachable_missing_dependencies() {
        let edges = BTreeMap::from([
            (1, BTreeSet::new()),
            (2, BTreeSet::from([1])),
            (3, BTreeSet::from([1])),
            (4, BTreeSet::from([2, 3])),
            (5, BTreeSet::new()),
        ]);

        let mut broken = edges;
        broken.remove(&3);
        assert_eq!(dependency_slice(&broken, [2]).map(|map| map.len()), Ok(2));
    }

    #[test]
    fn reports_all_missing_dependencies_reachable_from_roots() {
        let edges = BTreeMap::from([
            (1, BTreeSet::new()),
            (2, BTreeSet::from([1])),
            (3, BTreeSet::from([1])),
            (4, BTreeSet::from([2, 3])),
            (5, BTreeSet::new()),
        ]);

        let mut broken = edges;
        broken.remove(&3);
        assert_eq!(
            dependency_slice(&broken, [4, 8]),
            Err(BTreeSet::from([3, 8]))
        );
    }
}
