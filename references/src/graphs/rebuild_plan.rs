//! Incremental rebuild planner.

use std::collections::{BTreeMap, BTreeSet};

use self::{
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

pub mod affected_consumers {
    //! Change impact across dependencies.

    use std::collections::{BTreeMap, BTreeSet};

    use super::{reachable_nodes::reachable_nodes, reverse_dependencies::reverse_dependencies};
    /// Includes changed IDs and every transitive dependent.
    #[must_use]
    pub fn affected_consumers<K: Ord + Copy>(
        requires: &BTreeMap<K, BTreeSet<K>>,
        changes: impl IntoIterator<Item = K>,
    ) -> BTreeSet<K> {
        reachable_nodes(&reverse_dependencies(requires), changes)
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        #[test]
        fn finds_transitive_consumers_including_changed_nodes() {
            let edges = BTreeMap::from([
                (1, BTreeSet::new()),
                (2, BTreeSet::from([1])),
                (3, BTreeSet::from([1])),
                (4, BTreeSet::from([2, 3])),
                (5, BTreeSet::new()),
            ]);

            assert_eq!(affected_consumers(&edges, [2]), BTreeSet::from([2, 4]));
            assert_eq!(
                affected_consumers(&edges, [1, 6]),
                BTreeSet::from([1, 2, 3, 4, 6])
            );
        }

        #[test]
        fn no_changes_have_no_affected_consumers() {
            let edges = BTreeMap::from([
                (1, BTreeSet::new()),
                (2, BTreeSet::from([1])),
                (3, BTreeSet::from([1])),
                (4, BTreeSet::from([2, 3])),
                (5, BTreeSet::new()),
            ]);
            assert!(affected_consumers(&edges, []).is_empty());
        }
    }
}

pub mod dependency_layers {
    //! Parallel dependency layers.

    use std::collections::{BTreeMap, BTreeSet};

    use super::{
        missing_dependencies::missing_dependencies, reverse_dependencies::reverse_dependencies,
    };

    /// A graph cannot be executed as submitted.
    #[derive(Debug, PartialEq, Eq)]
    pub enum PlanError<K> {
        /// Undeclared inputs and their direct consumers.
        Missing(BTreeMap<K, BTreeSet<K>>),
        /// Tasks blocked by a cycle, including downstream dependents.
        Blocked(BTreeSet<K>),
    }

    /// Returns stable parallel waves, with prerequisites in earlier waves.
    ///
    /// # Errors
    /// Reports missing prerequisites first, then any tasks left blocked by cycles.
    pub fn dependency_layers<K: Ord + Copy>(
        requires: &BTreeMap<K, BTreeSet<K>>,
    ) -> Result<Vec<Vec<K>>, PlanError<K>> {
        let missing = missing_dependencies(requires);
        if !missing.is_empty() {
            return Err(PlanError::Missing(missing));
        }
        let dependents = reverse_dependencies(requires);
        let mut waiting: BTreeMap<_, _> = requires
            .iter()
            .map(|(&id, inputs)| (id, inputs.len()))
            .collect();
        let mut ready: BTreeSet<_> = waiting
            .iter()
            .filter_map(|(&id, &count)| (count == 0).then_some(id))
            .collect();
        let mut waves = Vec::new();
        while !ready.is_empty() {
            let wave: Vec<_> = std::mem::take(&mut ready).into_iter().collect();
            for id in &wave {
                waiting.remove(id);
                for consumer in dependents.get(id).into_iter().flatten() {
                    if let Some(count) = waiting.get_mut(consumer) {
                        *count = count.saturating_sub(1);
                        if *count == 0 {
                            ready.insert(*consumer);
                        }
                    }
                }
            }
            waves.push(wave);
        }
        if waiting.is_empty() {
            Ok(waves)
        } else {
            Err(PlanError::Blocked(waiting.into_keys().collect()))
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        #[test]
        fn orders_nodes_in_dependency_layers() {
            let edges = BTreeMap::from([
                (1, BTreeSet::new()),
                (2, BTreeSet::from([1])),
                (3, BTreeSet::from([1])),
                (4, BTreeSet::from([2, 3])),
                (5, BTreeSet::new()),
            ]);

            assert_eq!(
                dependency_layers(&edges),
                Ok(vec![vec![1, 5], vec![2, 3], vec![4]])
            );
        }

        #[test]
        fn reports_blocked_nodes_and_missing_dependencies() {
            let edges = BTreeMap::from([
                (1, BTreeSet::new()),
                (2, BTreeSet::from([1])),
                (3, BTreeSet::from([1])),
                (4, BTreeSet::from([2, 3])),
                (5, BTreeSet::new()),
            ]);

            let mut changed = edges;
            changed.insert(2, BTreeSet::from([2]));
            assert_eq!(
                dependency_layers(&changed),
                Err(PlanError::Blocked(BTreeSet::from([2, 4])))
            );
            changed.remove(&3);
            assert!(matches!(
                dependency_layers(&changed),
                Err(PlanError::Missing(_))
            ));
        }
    }
}

pub mod missing_dependencies {
    //! Unresolved dependency diagnostics.

    use std::collections::{BTreeMap, BTreeSet};

    use super::reverse_dependencies::reverse_dependencies;
    /// Maps undeclared dependencies to all nodes directly requiring them.
    #[must_use]
    pub fn missing_dependencies<K: Ord + Copy>(
        requires: &BTreeMap<K, BTreeSet<K>>,
    ) -> BTreeMap<K, BTreeSet<K>> {
        let mut references = reverse_dependencies(requires);
        references.retain(|id, _| !requires.contains_key(id));
        references
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        #[test]
        fn complete_graph_has_no_missing_dependencies() {
            let edges = BTreeMap::from([
                (1, BTreeSet::new()),
                (2, BTreeSet::from([1])),
                (3, BTreeSet::from([1])),
                (4, BTreeSet::from([2, 3])),
                (5, BTreeSet::new()),
            ]);

            assert!(missing_dependencies(&edges).is_empty());
        }

        #[test]
        fn reports_consumers_of_missing_dependency() {
            let edges = BTreeMap::from([
                (1, BTreeSet::new()),
                (2, BTreeSet::from([1])),
                (3, BTreeSet::from([1])),
                (4, BTreeSet::from([2, 3])),
                (5, BTreeSet::new()),
            ]);

            let mut broken = edges;
            broken.remove(&1);
            assert_eq!(
                missing_dependencies(&broken),
                BTreeMap::from([(1, BTreeSet::from([2, 3]))])
            );
        }
    }
}

pub mod reachable_nodes {
    //! Reachable graph nodes.

    use std::collections::{BTreeMap, BTreeSet};

    /// Returns all nodes reachable from the seeds, even seeds absent from the adjacency map.
    #[must_use]
    pub fn reachable_nodes<K: Ord + Copy>(
        edges: &BTreeMap<K, BTreeSet<K>>,
        seeds: impl IntoIterator<Item = K>,
    ) -> BTreeSet<K> {
        let mut stack: Vec<_> = seeds.into_iter().collect();
        let mut seen = BTreeSet::new();
        while let Some(node) = stack.pop() {
            if seen.insert(node)
                && let Some(next) = edges.get(&node)
            {
                stack.extend(next);
            }
        }
        seen
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        #[test]
        fn finds_reachable_nodes_in_cycles_and_preserves_unknown_roots() {
            let edges = BTreeMap::from([
                (1, BTreeSet::new()),
                (2, BTreeSet::from([1])),
                (3, BTreeSet::from([1])),
                (4, BTreeSet::from([2, 3])),
                (5, BTreeSet::new()),
            ]);

            let mut cycle = edges;
            cycle.insert(1, BTreeSet::from([4]));
            assert_eq!(
                reachable_nodes(&cycle, [2, 9]),
                BTreeSet::from([1, 2, 3, 4, 9])
            );
        }

        #[test]
        fn no_roots_have_no_reachable_nodes() {
            let edges = BTreeMap::from([
                (1, BTreeSet::new()),
                (2, BTreeSet::from([1])),
                (3, BTreeSet::from([1])),
                (4, BTreeSet::from([2, 3])),
                (5, BTreeSet::new()),
            ]);

            let mut cycle = edges;
            cycle.insert(1, BTreeSet::from([4]));
            assert!(reachable_nodes(&cycle, []).is_empty());
        }
    }
}

pub mod reverse_dependencies {
    //! Reverse dependency index.

    use std::collections::{BTreeMap, BTreeSet};

    /// Reverses every dependency and retains all mentioned nodes.
    #[must_use]
    pub fn reverse_dependencies<K: Ord + Copy>(
        requires: &BTreeMap<K, BTreeSet<K>>,
    ) -> BTreeMap<K, BTreeSet<K>> {
        let mut result = BTreeMap::<K, BTreeSet<K>>::new();
        for (&node, inputs) in requires {
            result.entry(node).or_default();
            for &input in inputs {
                result.entry(input).or_default().insert(node);
            }
        }
        result
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        #[test]
        fn reverses_edges_and_recovers_original_graph_when_reversed_again() {
            let edges = BTreeMap::from([
                (1, BTreeSet::new()),
                (2, BTreeSet::from([1])),
                (3, BTreeSet::from([1])),
                (4, BTreeSet::from([2, 3])),
                (5, BTreeSet::new()),
            ]);

            let reverse = reverse_dependencies(&edges);
            assert_eq!(reverse.get(&1), Some(&BTreeSet::from([2, 3])));
            assert_eq!(reverse_dependencies(&reverse), edges);
        }

        #[test]
        fn includes_dependency_without_its_own_graph_entry() {
            assert_eq!(
                reverse_dependencies(&BTreeMap::from([(1, BTreeSet::from([2]))])).get(&2),
                Some(&BTreeSet::from([1]))
            );
        }
    }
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
