//! Transitive blockers per task.

use crate::{
    affected_consumers::affected_consumers, cycle_members::cycle_members,
    missing_dependencies::missing_dependencies,
};
use std::collections::{BTreeMap, BTreeSet};
/// Trace every task back to missing inputs and cyclic prerequisites.
/// Include a cycle member among its own causes. Omit unblocked tasks. Report missing identifiers as causes only.
#[must_use]
pub fn root_blockers<K: Ord + Copy>(
    requires: &BTreeMap<K, BTreeSet<K>>,
) -> BTreeMap<K, BTreeSet<K>> {
    let mut blocked = BTreeMap::<K, BTreeSet<K>>::new();
    let causes = cycle_members(requires)
        .into_iter()
        .chain(missing_dependencies(requires).into_keys());
    for cause in causes {
        for task in affected_consumers(requires, [cause]) {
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
    fn complete_acyclic_graph_has_no_root_blockers() {
        assert_eq!(
            root_blockers(&BTreeMap::from([(1, BTreeSet::new())])),
            BTreeMap::new()
        );
    }
}
