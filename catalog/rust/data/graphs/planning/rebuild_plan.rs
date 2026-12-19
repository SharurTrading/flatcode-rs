//! Incremental rebuild planner.

use std::collections::{BTreeMap, BTreeSet};

use crate::{
    affected_consumers::affected_consumers,
    dependency_layers::{PlanError, dependency_layers},
};

/// Returns the earliest parallel waves for a change set and its dependents.
/// Unaffected prerequisites are already available. Unknown changes are ignored.
///
/// # Errors
/// Rejects unknown dependencies or cycles anywhere in the graph.
pub fn rebuild_plan<K: Ord + Copy>(
    requires: &BTreeMap<K, BTreeSet<K>>,
    changes: impl IntoIterator<Item = K>,
) -> Result<Vec<Vec<K>>, PlanError<K>> {
    let all = dependency_layers(requires)?;
    let affected = affected_consumers(requires, changes);
    if requires.keys().all(|id| affected.contains(id)) {
        return Ok(all);
    }
    // Filtering precomputed waves would still make changed tasks wait for cached inputs.
    let pending = requires
        .iter()
        .filter(|(id, _)| affected.contains(id))
        .map(|(&id, inputs)| (id, inputs.intersection(&affected).copied().collect()))
        .collect();
    dependency_layers(&pending)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn independent_changes_start_together_even_when_one_depends_on_cached_work() {
        let graph = BTreeMap::from([
            (1, BTreeSet::new()),
            (2, BTreeSet::from([1])),
            (3, BTreeSet::from([2])),
            (4, BTreeSet::new()),
            (5, BTreeSet::from([3, 4])),
        ]);
        assert_eq!(rebuild_plan(&graph, [3, 4]), Ok(vec![vec![3, 4], vec![5]]));
    }

    #[test]
    fn plans_only_affected_nodes_and_ignores_unknown_changes() {
        let edges = BTreeMap::from([
            (1, BTreeSet::new()),
            (2, BTreeSet::from([1])),
            (3, BTreeSet::from([1])),
            (4, BTreeSet::from([2, 3])),
            (5, BTreeSet::new()),
        ]);

        assert_eq!(rebuild_plan(&edges, [2, 9]), Ok(vec![vec![2], vec![4]]));
        assert_eq!(rebuild_plan(&edges, []), Ok(vec![]));
    }

    #[test]
    fn rejects_cycles_even_outside_affected_nodes() {
        let edges = BTreeMap::from([
            (1, BTreeSet::new()),
            (2, BTreeSet::from([1])),
            (3, BTreeSet::from([1])),
            (4, BTreeSet::from([2, 3])),
            (5, BTreeSet::new()),
        ]);

        let mut cycle = edges;
        cycle.insert(5, BTreeSet::from([5]));
        assert!(rebuild_plan(&cycle, [2]).is_err());
    }
}
