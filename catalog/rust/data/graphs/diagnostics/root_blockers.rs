//! Transitive blockers per task.

use crate::{
    cycle_members::cycle_members, missing_dependencies::missing_dependencies,
    reachable_nodes::reachable_nodes, reverse_dependencies::reverse_dependencies,
};
use std::collections::{BTreeMap, BTreeSet};
/// Trace every task back to missing inputs and cyclic prerequisites.
/// Include a cycle member among its own causes. Omit unblocked tasks. Report missing identifiers as causes only.
#[must_use]
pub fn root_blockers<K: Ord + Copy>(
    requires: &BTreeMap<K, BTreeSet<K>>,
) -> BTreeMap<K, BTreeSet<K>> {
    let mut blocked = BTreeMap::<K, BTreeSet<K>>::new();
    let cycles = cycle_members(requires);
    let missing = missing_dependencies(requires);
    if cycles.is_empty() && missing.is_empty() {
        return blocked;
    }
    let consumers = reverse_dependencies(requires);
    for cause in cycles.into_iter().chain(missing.into_keys()) {
        for task in reachable_nodes(&consumers, [cause]) {
            if requires.contains_key(&task) {
                blocked.entry(task).or_default().insert(cause);
            }
        }
    }
    blocked
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn traces_a_cycle_and_a_missing_input_through_shared_consumers() {
        let graph = BTreeMap::from([
            (1, BTreeSet::from([1])),
            (2, BTreeSet::from([1, 4])),
            (3, BTreeSet::from([2])),
            (5, BTreeSet::new()),
        ]);
        assert_eq!(
            root_blockers(&graph),
            BTreeMap::from([
                (1, BTreeSet::from([1])),
                (2, BTreeSet::from([1, 4])),
                (3, BTreeSet::from([1, 4]))
            ])
        );
    }

    #[test]
    fn separate_missing_inputs_only_combine_at_shared_consumers() {
        let graph = BTreeMap::from([
            (1, BTreeSet::from([8])),
            (2, BTreeSet::from([9])),
            (3, BTreeSet::from([1, 2])),
        ]);
        assert_eq!(
            root_blockers(&graph),
            BTreeMap::from([
                (1, BTreeSet::from([8])),
                (2, BTreeSet::from([9])),
                (3, BTreeSet::from([8, 9])),
            ])
        );
    }

    #[test]
    fn complete_acyclic_graph_has_no_root_blockers() {
        assert_eq!(
            root_blockers(&BTreeMap::from([(1, BTreeSet::new())])),
            BTreeMap::new()
        );
    }
}
