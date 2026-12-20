//! Dependency waves or exact cycle members.

use self::{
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

pub mod cycle_members {
    //! Exact cycle members.

    use super::strong_components::strong_components;
    use std::collections::{BTreeMap, BTreeSet};
    /// Identify nodes that belong to directed cycles, excluding downstream consumers.
    /// Count self loops. Missing targets have no outgoing edges.
    #[must_use]
    pub fn cycle_members<K: Ord + Copy>(edges: &BTreeMap<K, BTreeSet<K>>) -> BTreeSet<K> {
        strong_components(edges)
            .into_iter()
            .filter(|group| {
                group.len() > 1
                    || group
                        .iter()
                        .any(|n| edges.get(n).is_some_and(|next| next.contains(n)))
            })
            .flatten()
            .collect()
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn distinguishes_a_cycle_and_self_loop_from_blocked_consumers() {
            let edges = BTreeMap::from([
                (1, BTreeSet::from([2])),
                (2, BTreeSet::from([1])),
                (3, BTreeSet::from([2])),
                (4, BTreeSet::from([4])),
            ]);
            assert_eq!(cycle_members(&edges), BTreeSet::from([1, 2, 4]));
        }

        #[test]
        fn a_dangling_edge_cannot_complete_a_cycle() {
            assert_eq!(
                cycle_members(&BTreeMap::from([(1, BTreeSet::from([2]))])),
                BTreeSet::new()
            );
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

pub mod strong_components {
    //! Strongly connected components.

    use super::reverse_dependencies::reverse_dependencies;
    use std::collections::{BTreeMap, BTreeSet};
    /// Partition a directed graph into maximal mutually reachable groups without recursion.
    /// Include isolated and target-only nodes. Groups follow source to sink order.
    #[must_use]
    pub fn strong_components<K: Ord + Copy>(edges: &BTreeMap<K, BTreeSet<K>>) -> Vec<BTreeSet<K>> {
        let reverse = reverse_dependencies(edges);
        let mut order = Vec::new();
        let mut visited = BTreeSet::new();
        for &root in reverse.keys() {
            let mut work = vec![(root, false)];
            while let Some((node, exiting)) = work.pop() {
                if exiting {
                    order.push(node);
                } else if visited.insert(node) {
                    work.push((node, true));
                    work.extend(
                        edges
                            .get(&node)
                            .into_iter()
                            .flatten()
                            .map(|&next| (next, false)),
                    );
                }
            }
        }
        let mut groups = Vec::new();
        for root in order.into_iter().rev() {
            if !visited.contains(&root) {
                continue;
            }
            let mut pending = vec![root];
            let mut group = BTreeSet::new();
            while let Some(node) = pending.pop() {
                if visited.remove(&node) {
                    group.insert(node);
                    pending.extend(reverse.get(&node).into_iter().flatten());
                }
            }
            groups.push(group);
        }
        groups
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn keeps_target_only_nodes_and_isolates_separate() {
            let edges = BTreeMap::from([
                (1, BTreeSet::from([2])),
                (2, BTreeSet::from([1, 3])),
                (4, BTreeSet::new()),
            ]);
            let groups = strong_components(&edges);
            assert_eq!(groups.len(), 3);
            assert!(groups.contains(&BTreeSet::from([4])));
            let connected = groups.iter().position(|x| x.contains(&1)).unwrap();
            let terminal = groups.iter().position(|x| x.contains(&3)).unwrap();
            assert_eq!(groups[connected], BTreeSet::from([1, 2]));
            assert!(connected < terminal);
        }

        #[test]
        fn compares_every_three_node_graph_with_mutual_reachability() {
            for mask in 0..512_u16 {
                let mut edges = BTreeMap::new();
                for (node, shift) in [(0, 0), (1, 3), (2, 6)] {
                    edges.insert(
                        node,
                        (0..3)
                            .filter(|&next| ((mask >> shift) >> next) & 1 == 1)
                            .collect::<BTreeSet<_>>(),
                    );
                }
                let groups = strong_components(&edges);
                assert_eq!(groups.iter().map(BTreeSet::len).sum::<usize>(), 3);
                for a in 0..3 {
                    for b in 0..3 {
                        let reaches = |x, y| {
                            x == y
                                || edges[&x].contains(&y)
                                || edges[&x].iter().any(|z| edges[z].contains(&y))
                        };
                        assert_eq!(
                            groups.iter().any(|g| g.contains(&a) && g.contains(&b)),
                            reaches(a, b) && reaches(b, a),
                            "graph {mask}, {a}, {b}"
                        );
                    }
                }
            }
        }
    }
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
