//! Incremental rebuild planner.

use std::collections::{BTreeMap, BTreeSet};

use crate::{
    affected_consumers::affected_consumers,
    dependency_layers::{PlanError, dependency_layers},
};

/// Returns nonempty execution waves for a change set and its dependents.
///
/// # Errors
/// Rejects unknown dependencies or cycles anywhere in the graph.
pub fn rebuild_plan<K: Ord + Copy>(
    requires: &BTreeMap<K, BTreeSet<K>>,
    changes: impl IntoIterator<Item = K>,
) -> Result<Vec<Vec<K>>, PlanError<K>> {
    let mut waves = dependency_layers(requires)?;
    let affected = affected_consumers(requires, changes);
    for wave in &mut waves {
        wave.retain(|node| affected.contains(node));
    }
    waves.retain(|wave| !wave.is_empty());
    Ok(waves)
}

#[cfg(test)]
mod tests {
    use super::*;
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
