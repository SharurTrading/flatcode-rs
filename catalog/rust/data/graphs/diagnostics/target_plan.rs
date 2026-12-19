//! Plan only requested targets.

use crate::{
    cycle_plan::{GraphFault, cycle_plan},
    dependency_slice::dependency_slice,
};
use std::collections::{BTreeMap, BTreeSet};
/// Failure while resolving a selected graph.
#[derive(Debug, PartialEq, Eq)]
pub enum TargetFault<K> {
    /// Undefined roots or reachable inputs.
    Undefined(BTreeSet<K>),
    /// The selected subgraph cannot be scheduled.
    Graph(GraphFault<K>),
}
/// Plan selected tasks with all transitive prerequisites, isolating unrelated errors.
/// Unknown targets and missing reachable inputs share an error. Cycles outside the selected graph are ignored.
///
/// # Errors
/// Reports undefined IDs before cycle diagnostics.
pub fn target_plan<K: Ord + Copy>(
    requires: &BTreeMap<K, BTreeSet<K>>,
    targets: impl IntoIterator<Item = K>,
) -> Result<Vec<Vec<K>>, TargetFault<K>> {
    let graph = dependency_slice(requires, targets).map_err(TargetFault::Undefined)?;
    cycle_plan(&graph).map_err(TargetFault::Graph)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn isolates_a_selected_plan_from_an_unrelated_cycle() {
        let graph = BTreeMap::from([
            (1, BTreeSet::new()),
            (2, BTreeSet::from([1])),
            (3, BTreeSet::from([3])),
        ]);
        assert_eq!(target_plan(&graph, [2]), Ok(vec![vec![1], vec![2]]));
        assert_eq!(
            target_plan(&graph, [3]),
            Err(TargetFault::Graph(GraphFault::Cycles(BTreeSet::from([3]))))
        );
    }

    #[test]
    fn collects_absent_targets_and_inputs_together() {
        let graph = BTreeMap::from([(1, BTreeSet::from([2]))]);
        assert_eq!(
            target_plan(&graph, [1, 4]),
            Err(TargetFault::Undefined(BTreeSet::from([2, 4])))
        );
    }
}
