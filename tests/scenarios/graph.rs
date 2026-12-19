use crate::{
    affected_consumers::affected_consumers, condensation::condensation,
    cycle_members::cycle_members, cycle_plan::cycle_plan, dependency_layers::dependency_layers,
    rebuild_plan::rebuild_plan,
};
use std::collections::{BTreeMap, BTreeSet};

#[test]
fn all_four_node_directed_graphs_without_self_edges_match_transitive_closure() {
    let links: Vec<_> = (0..4)
        .flat_map(|a| (0..4).filter(move |b| a != *b).map(move |b| (a, b)))
        .collect();
    for bits in 0_u16..4096 {
        let mut requires: BTreeMap<_, BTreeSet<_>> =
            (0..4).map(|id| (id, BTreeSet::new())).collect();
        let mut reachable = [[false; 4]; 4];
        for (bit, &(a, b)) in links.iter().enumerate() {
            if bits & (1 << bit) != 0 {
                requires.entry(a).or_default().insert(b);
                reachable[a][b] = true;
            }
        }
        for via in 0..4 {
            for from in 0..4 {
                for to in 0..4 {
                    reachable[from][to] |= reachable[from][via] && reachable[via][to];
                }
            }
        }
        let cycle = (0..4).any(|node| reachable[node][node]);
        let cyclic = (0..4).filter(|&node| reachable[node][node]).collect();
        assert_eq!(cycle_members(&requires), cyclic, "{requires:?}");
        assert!(dependency_layers(&condensation(&requires)).is_ok());
        let layers = dependency_layers(&requires);
        assert_eq!(cycle_plan(&requires).as_ref().ok(), layers.as_ref().ok());
        assert_eq!(layers.is_err(), cycle, "{requires:?}");
        if let Ok(waves) = layers {
            let levels: BTreeMap<_, _> = waves
                .iter()
                .enumerate()
                .flat_map(|(level, wave)| wave.iter().map(move |&id| (id, level)))
                .collect();
            assert_eq!(levels.len(), 4);
            assert_eq!(waves.iter().map(Vec::len).sum::<usize>(), 4);
            for (id, inputs) in &requires {
                let earliest = inputs
                    .iter()
                    .map(|node| levels[node].saturating_add(1))
                    .max()
                    .unwrap_or(0);
                assert_eq!(levels[id], earliest);
            }
        }
        for &seed in requires.keys() {
            let expected: BTreeSet<_> = (0..4)
                .filter(|&node| node == seed || reachable[node][seed])
                .collect();
            assert_eq!(affected_consumers(&requires, [seed]), expected);
            if !cycle {
                let plan = rebuild_plan(&requires, [seed]).expect("acyclic");
                assert_eq!(
                    plan.into_iter().flatten().collect::<BTreeSet<_>>(),
                    expected
                );
            }
        }
    }
}

#[test]
fn combined_schedule_matches_individual_operations_on_four_ordered_tasks() {
    use crate::{task_schedule::task_schedule, task_slack::task_slack, task_windows::task_windows};

    let possible_edges = [(1, 0), (2, 0), (2, 1), (3, 0), (3, 1), (3, 2)];
    for mask in 0..64 {
        let mut graph: BTreeMap<_, _> = (0..4).map(|id| (id, BTreeSet::new())).collect();
        for (bit, (task, input)) in possible_edges.into_iter().enumerate() {
            if mask & (1 << bit) != 0 {
                graph.entry(task).or_default().insert(input);
            }
        }
        let layers = dependency_layers(&graph).unwrap();
        // Base three covers every assignment of zero, one or two ticks per task.
        for assignment in 0..3_u64.pow(4) {
            let durations = (0..4)
                .map(|id| (id, assignment / 3_u64.pow(id) % 3))
                .collect();
            let schedule = task_schedule(&graph, &durations).unwrap();
            let windows = task_windows(&graph, &durations).unwrap();
            let slack = task_slack(&graph, &durations).unwrap();
            assert_eq!(schedule.layers, layers);
            assert_eq!(
                schedule.finish,
                windows.values().map(|w| w.end).max().unwrap()
            );
            assert_eq!(schedule.times.len(), graph.len());
            for (task, time) in schedule.times {
                assert_eq!(time.start..time.finish, windows[&task]);
                assert_eq!(time.slack, slack[&task]);
            }
        }
    }
}
