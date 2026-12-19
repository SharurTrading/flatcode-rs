//! Dependency waves or exact cycle members.

use crate::{
    cycle_members::cycle_members,
    dependency_layers::{PlanError, dependency_layers},
};
use std::collections::{BTreeMap, BTreeSet};
/// Why the submitted dependency graph has no complete schedule.
#[derive(Debug, PartialEq, Eq)]
pub enum GraphFault<K> {
    /// Missing inputs mapped to their direct consumers.
    Missing(BTreeMap<K, BTreeSet<K>>),
    /// Exactly those nodes on cycles, including self loops.
    Cycles(BTreeSet<K>),
}
/// Plan parallel dependency layers with separate missing prerequisite and cycle diagnostics.
/// Missing inputs take precedence. Blocked consumers outside cycles are excluded from errors.
///
/// # Errors
/// Returns `GraphFault` for incomplete or cyclic graphs.
pub fn cycle_plan<K: Ord + Copy>(
    requires: &BTreeMap<K, BTreeSet<K>>,
) -> Result<Vec<Vec<K>>, GraphFault<K>> {
    dependency_layers(requires).map_err(|error| match error {
        PlanError::Missing(missing) => GraphFault::Missing(missing),
        PlanError::Blocked(_) => GraphFault::Cycles(cycle_members(requires)),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sorts_parallel_tasks_after_their_shared_prerequisite() {
        let dependencies = BTreeMap::from([
            (1, BTreeSet::new()),
            (2, BTreeSet::from([1])),
            (3, BTreeSet::from([1])),
        ]);
        assert_eq!(cycle_plan(&dependencies), Ok(vec![vec![1], vec![2, 3]]));
    }

    #[test]
    fn reports_missing_inputs_before_cycles_and_excludes_innocent_consumers() {
        let mut dependencies =
            BTreeMap::from([(1, BTreeSet::from([1])), (2, BTreeSet::from([1, 3]))]);
        assert_eq!(
            cycle_plan(&dependencies),
            Err(GraphFault::Missing(BTreeMap::from([(
                3,
                BTreeSet::from([2])
            )])))
        );
        dependencies.insert(3, BTreeSet::new());
        assert_eq!(
            cycle_plan(&dependencies),
            Err(GraphFault::Cycles(BTreeSet::from([1])))
        );
    }
}
