//! Redundant dependency audit.

use std::collections::{BTreeMap, BTreeSet};

use crate::{
    dependency_layers::{PlanError, dependency_layers},
    reachable_nodes::reachable_nodes,
};
/// Finds direct edges with an alternate path of at least two hops.
///
/// # Errors
/// Rejects any missing inputs or cyclic prerequisites.
pub fn redundant_edges<K: Ord + Copy>(
    requires: &BTreeMap<K, BTreeSet<K>>,
) -> Result<Vec<(K, K)>, PlanError<K>> {
    dependency_layers(requires)?;
    let mut redundant = Vec::new();
    for (&node, inputs) in requires {
        if inputs.len() < 2 {
            continue;
        }
        let indirect = reachable_nodes(
            requires,
            inputs
                .iter()
                .filter_map(|id| requires.get(id))
                .flatten()
                .copied(),
        );
        redundant.extend(inputs.intersection(&indirect).map(|&input| (node, input)));
    }
    Ok(redundant)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reports_edges_covered_by_transitive_dependencies() {
        let edges = BTreeMap::from([
            (1, BTreeSet::new()),
            (2, BTreeSet::from([1])),
            (3, BTreeSet::from([1])),
            (4, BTreeSet::from([2, 3])),
            (5, BTreeSet::new()),
        ]);

        assert_eq!(redundant_edges(&edges), Ok(vec![]));
        let mut graph = edges;
        graph.entry(4).or_default().insert(1);
        assert_eq!(redundant_edges(&graph), Ok(vec![(4, 1)]));
    }

    #[test]
    fn rejects_cycles() {
        let edges = BTreeMap::from([
            (1, BTreeSet::new()),
            (2, BTreeSet::from([1])),
            (3, BTreeSet::from([1])),
            (4, BTreeSet::from([2, 3])),
            (5, BTreeSet::new()),
        ]);

        let mut graph = edges;
        graph.entry(4).or_default().insert(1);
        graph.entry(1).or_default().insert(4);
        assert!(redundant_edges(&graph).is_err());
    }
}
