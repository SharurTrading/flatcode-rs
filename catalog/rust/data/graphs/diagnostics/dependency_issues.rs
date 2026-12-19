//! Missing references, cycles and the consumers they affect.

use std::collections::{BTreeMap, BTreeSet};

use crate::{
    affected_consumers::affected_consumers, missing_dependencies::missing_dependencies,
    strong_components::strong_components,
};

/// Structural faults in a directed dependency graph.
#[derive(Debug, PartialEq, Eq)]
pub struct DependencyIssues<K> {
    /// Each undeclared input and all nodes referring to it directly.
    pub missing: BTreeMap<K, BTreeSet<K>>,
    /// Maximal cyclic groups, including self-loops, ordered by smallest member.
    pub cycles: Vec<BTreeSet<K>>,
    /// Noncyclic nodes that depend directly or transitively on a fault.
    pub dependents: BTreeSet<K>,
}

/// Each key declares a node, even if it has no inputs. Edges point to prerequisites.
/// Report missing references and cycles together without enumerating paths.
#[must_use]
pub fn dependency_issues<K: Ord + Copy>(
    requires: &BTreeMap<K, BTreeSet<K>>,
) -> DependencyIssues<K> {
    let missing = missing_dependencies(requires);
    let mut cycles = strong_components(requires);
    cycles.retain(|group| {
        group.len() > 1
            || group
                .iter()
                .any(|id| requires.get(id).is_some_and(|inputs| inputs.contains(id)))
    });
    cycles.sort_unstable_by_key(|group| group.first().copied());

    let causes = || missing.keys().chain(cycles.iter().flatten());
    let mut dependents = if missing.is_empty() && cycles.is_empty() {
        BTreeSet::new()
    } else {
        affected_consumers(requires, causes().copied())
    };
    for cause in causes() {
        dependents.remove(cause);
    }
    DependencyIssues {
        missing,
        cycles,
        dependents,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_cycle_affects_its_consumers_but_spares_its_healthy_prerequisite() {
        let requires = BTreeMap::from([
            (1, BTreeSet::from([2, 3])),
            (2, BTreeSet::from([1])),
            (3, BTreeSet::new()),
            (4, BTreeSet::from([1])),
            (5, BTreeSet::from([4])),
        ]);

        assert_eq!(
            dependency_issues(&requires).dependents,
            BTreeSet::from([4, 5])
        );
    }

    #[test]
    fn a_one_way_dependency_keeps_two_cycles_separate_and_sorted() {
        let requires = BTreeMap::from([
            (1, BTreeSet::from([2])),
            (2, BTreeSet::from([1])),
            (3, BTreeSet::from([4, 1])),
            (4, BTreeSet::from([3])),
        ]);

        let issues = dependency_issues(&requires);
        assert_eq!(
            issues.cycles,
            vec![BTreeSet::from([1, 2]), BTreeSet::from([3, 4])]
        );
        assert!(issues.dependents.is_empty());
    }

    #[test]
    fn a_self_loop_still_reports_its_missing_input_alongside_other_direct_users() {
        let requires = BTreeMap::from([
            (1, BTreeSet::from([1, 9])),
            (2, BTreeSet::from([9])),
            (3, BTreeSet::from([2])),
        ]);

        let issues = dependency_issues(&requires);
        assert_eq!(
            issues.missing,
            BTreeMap::from([(9, BTreeSet::from([1, 2]))])
        );
        assert_eq!(issues.cycles, vec![BTreeSet::from([1])]);
        assert_eq!(issues.dependents, BTreeSet::from([2, 3]));
    }

    #[test]
    fn declared_leaves_and_their_consumers_have_no_faults() {
        let requires = BTreeMap::from([(1, BTreeSet::new()), (2, BTreeSet::from([1]))]);

        let issues = dependency_issues(&requires);
        assert_eq!(
            issues,
            DependencyIssues {
                missing: BTreeMap::new(),
                cycles: Vec::new(),
                dependents: BTreeSet::new(),
            }
        );
    }
}
