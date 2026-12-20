//! Dependency waves and root causes for a partially blocked graph.

pub use self::dependency_layers::PlanError;
use self::{dependency_layers::dependency_layers, root_blockers::root_blockers};
use std::collections::{BTreeMap, BTreeSet};

/// A schedule and diagnostics covering every declared task.
#[derive(Debug, PartialEq, Eq)]
pub struct PartialPlan<K> {
    /// Earliest parallel waves of unblocked tasks, sorted within each wave.
    pub waves: Vec<Vec<K>>,
    /// Each blocked task and all reachable missing inputs and cycle members.
    pub blocked: BTreeMap<K, BTreeSet<K>>,
}

/// Plan all unblocked tasks and diagnose all blocked tasks together.
/// Each key declares a task, even if it has no prerequisites. Edges point to inputs.
/// Cycle members count among their own causes; undeclared IDs appear only as causes.
///
/// # Errors
/// Propagates a planning error if the unblocked subgraph cannot be scheduled.
pub fn partial_plan<K: Ord + Copy>(
    requires: &BTreeMap<K, BTreeSet<K>>,
) -> Result<PartialPlan<K>, PlanError<K>> {
    let blocked = root_blockers(requires);
    // Unblocked tasks have all their original prerequisites in this subgraph.
    let unblocked = requires
        .iter()
        .filter(|(task, _)| !blocked.contains_key(*task))
        .map(|(&task, inputs)| (task, inputs.clone()))
        .collect();
    let waves = dependency_layers(&unblocked)?;
    Ok(PartialPlan { waves, blocked })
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

pub mod root_blockers {
    //! Transitive blockers per task.

    use super::{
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
    fn plans_healthy_waves_while_tracing_all_faults_across_mixed_dependencies() {
        let graph = BTreeMap::from([
            ("source", BTreeSet::new()),
            ("compile", BTreeSet::from(["source"])),
            ("lint", BTreeSet::from(["source"])),
            ("package", BTreeSet::from(["compile", "lint"])),
            ("license", BTreeSet::new()),
            (
                "cycle-a",
                BTreeSet::from(["cycle-b", "missing-key", "source"]),
            ),
            ("cycle-b", BTreeSet::from(["cycle-a"])),
            (
                "publish",
                BTreeSet::from(["package", "cycle-a", "missing-token"]),
            ),
            ("deploy", BTreeSet::from(["publish"])),
            ("self", BTreeSet::from(["self"])),
        ]);

        assert_eq!(
            partial_plan(&graph),
            Ok(PartialPlan {
                waves: vec![
                    vec!["license", "source"],
                    vec!["compile", "lint"],
                    vec!["package"]
                ],
                blocked: BTreeMap::from([
                    (
                        "cycle-a",
                        BTreeSet::from(["cycle-a", "cycle-b", "missing-key"])
                    ),
                    (
                        "cycle-b",
                        BTreeSet::from(["cycle-a", "cycle-b", "missing-key"])
                    ),
                    (
                        "publish",
                        BTreeSet::from(["cycle-a", "cycle-b", "missing-key", "missing-token"])
                    ),
                    (
                        "deploy",
                        BTreeSet::from(["cycle-a", "cycle-b", "missing-key", "missing-token"])
                    ),
                    ("self", BTreeSet::from(["self"])),
                ]),
            })
        );
    }

    #[test]
    fn complete_acyclic_graph_places_every_task_in_its_earliest_wave() {
        let graph = BTreeMap::from([
            (1, BTreeSet::new()),
            (2, BTreeSet::from([1])),
            (3, BTreeSet::new()),
            (4, BTreeSet::from([2, 3])),
            (5, BTreeSet::from([3])),
        ]);

        assert_eq!(
            partial_plan(&graph),
            Ok(PartialPlan {
                waves: vec![vec![1, 3], vec![2, 5], vec![4]],
                blocked: BTreeMap::new(),
            })
        );
    }

    #[test]
    fn all_blocked_tasks_have_causes_and_no_waves() {
        let graph = BTreeMap::from([
            (1, BTreeSet::from([9])),
            (2, BTreeSet::from([2])),
            (3, BTreeSet::from([1, 2])),
        ]);

        assert_eq!(
            partial_plan(&graph),
            Ok(PartialPlan {
                waves: Vec::new(),
                blocked: BTreeMap::from([
                    (1, BTreeSet::from([9])),
                    (2, BTreeSet::from([2])),
                    (3, BTreeSet::from([2, 9])),
                ]),
            })
        );
    }

    #[test]
    fn empty_graph_has_no_waves_or_blockers() {
        assert_eq!(
            partial_plan(&BTreeMap::<u8, BTreeSet<u8>>::new()),
            Ok(PartialPlan {
                waves: Vec::new(),
                blocked: BTreeMap::new(),
            })
        );
    }

    #[test]
    fn all_three_task_graphs_with_one_undeclared_id_match_a_reference() {
        for mask in 0..4096_u16 {
            let mut graph = BTreeMap::new();
            let mut reachable = [[false; 4]; 4];
            for (task, shift) in [(0, 0), (1, 4), (2, 8)] {
                let inputs: BTreeSet<_> = (0..4)
                    .filter(|&input| ((mask >> shift) >> input) & 1 == 1)
                    .collect();
                for &input in &inputs {
                    reachable[task][input] = true;
                }
                graph.insert(task, inputs);
            }
            for via in 0..4 {
                let through = reachable[via];
                for paths in &mut reachable {
                    if paths[via] {
                        for (path, suffix) in paths.iter_mut().zip(through) {
                            *path |= suffix;
                        }
                    }
                }
            }
            let blocked = reachable
                .iter()
                .take(3)
                .enumerate()
                .filter_map(|(task, paths)| {
                    let causes: BTreeSet<_> = (0..4)
                        .filter(|&cause| paths[cause] && (cause == 3 || reachable[cause][cause]))
                        .collect();
                    (!causes.is_empty()).then_some((task, causes))
                })
                .collect();

            let mut finished = BTreeSet::new();
            let mut waves = Vec::new();
            loop {
                let wave: Vec<_> = graph
                    .iter()
                    .filter_map(|(&task, inputs)| {
                        (!finished.contains(&task) && inputs.is_subset(&finished)).then_some(task)
                    })
                    .collect();
                if wave.is_empty() {
                    break;
                }
                finished.extend(&wave);
                waves.push(wave);
            }

            assert_eq!(
                partial_plan(&graph),
                Ok(PartialPlan { waves, blocked }),
                "{graph:?}"
            );
        }
    }
}
