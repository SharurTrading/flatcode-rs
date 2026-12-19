use crate::change_schedule::{TaskTime, change_schedule, plan_records};
use std::collections::{BTreeMap, BTreeSet};

#[test]
fn incremental_schedule_matches_all_paths_on_four_ordered_tasks() {
    let possible_edges = [(1, 0), (2, 0), (2, 1), (3, 0), (3, 1), (3, 2)];
    for mask in 0..64 {
        let mut graph: BTreeMap<u32, BTreeSet<u32>> =
            (0..4).map(|id| (id, BTreeSet::new())).collect();
        for (bit, (task, input)) in possible_edges.into_iter().enumerate() {
            if mask & (1 << bit) != 0 {
                graph.get_mut(&task).unwrap().insert(input);
            }
        }

        // Increasing IDs let every nonempty subset represent one candidate path.
        let paths: Vec<Vec<_>> = (1..16)
            .map(|nodes| {
                (0..4)
                    .filter(|id| nodes & (1 << id) != 0)
                    .collect::<Vec<_>>()
            })
            .filter(|path| {
                path.windows(2)
                    .all(|edge| graph[&edge[1]].contains(&edge[0]))
            })
            .collect();
        for changed in 0..16 {
            let changes: BTreeSet<_> = (0..4).filter(|id| changed & (1 << id) != 0).collect();
            let affected: BTreeSet<_> = paths
                .iter()
                .filter(|path| changes.contains(&path[0]))
                .map(|path| *path.last().unwrap())
                .collect();
            let affected_paths: Vec<_> = paths
                .iter()
                .filter(|path| path.iter().all(|task| affected.contains(task)))
                .collect();
            let layers: Vec<Vec<_>> = (1..=4)
                .map(|depth| {
                    affected
                        .iter()
                        .copied()
                        .filter(|task| {
                            affected_paths
                                .iter()
                                .filter(|path| path.last() == Some(task))
                                .map(|path| path.len())
                                .max()
                                == Some(depth)
                        })
                        .collect::<Vec<_>>()
                })
                .filter(|layer| !layer.is_empty())
                .collect();

            let rows = graph.iter().map(|(&id, inputs)| (id, inputs));
            let planned_layers = plan_records(rows, changes.iter().copied()).unwrap();
            assert_eq!(planned_layers, layers, "graph {mask}, changes {changed}");

            for assignment in 0..3_u64.pow(4) {
                let durations: BTreeMap<_, _> = affected
                    .iter()
                    .map(|&id| (id, assignment / 3_u64.pow(id) % 3))
                    .collect();
                let weighted_paths: Vec<_> = affected_paths
                    .iter()
                    .map(|path| (path, path.iter().map(|id| durations[id]).sum::<u64>()))
                    .collect();
                let finish = weighted_paths
                    .iter()
                    .map(|(_, ticks)| *ticks)
                    .max()
                    .unwrap_or(0);
                let plan = change_schedule(&graph, &durations, &changes).unwrap();
                assert_eq!(plan.layers, layers);
                assert_eq!(plan.finish, finish);
                assert_eq!(
                    plan.times.keys().copied().collect::<BTreeSet<_>>(),
                    affected
                );

                for &task in &affected {
                    let end = weighted_paths
                        .iter()
                        .filter(|(path, _)| path.last() == Some(&task))
                        .map(|(_, ticks)| *ticks)
                        .max()
                        .unwrap();
                    let longest_through_task = weighted_paths
                        .iter()
                        .filter(|(path, _)| path.contains(&task))
                        .map(|(_, ticks)| *ticks)
                        .max()
                        .unwrap();
                    assert_eq!(
                        plan.times[&task],
                        TaskTime {
                            start: end.checked_sub(durations[&task]).unwrap(),
                            finish: end,
                            slack: finish.checked_sub(longest_through_task).unwrap(),
                        },
                        "graph {mask}, changes {changed}, durations {assignment}, task {task}"
                    );
                }
            }
        }
    }
}
