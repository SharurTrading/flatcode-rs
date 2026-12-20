//! Dependency waves and root causes for a partially blocked graph.

pub use crate::dependency_layers::PlanError;
use crate::{dependency_layers::dependency_layers, root_blockers::root_blockers};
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
