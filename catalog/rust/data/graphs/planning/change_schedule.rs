//! Incremental scheduling of changed tasks and their consumers.

pub use crate::task_schedule::{Schedule, TaskTime};
use crate::{
    affected_consumers::affected_consumers,
    cycle_plan::{GraphFault, cycle_plan},
    task_schedule::{ScheduleError, task_schedule},
};
use std::{
    borrow::Borrow,
    collections::{BTreeMap, BTreeSet, btree_map::Entry},
};

/// The first obstacle to planning the affected work.
#[derive(Debug, PartialEq, Eq)]
pub enum ChangeScheduleError<K> {
    /// Task IDs repeated in the input records.
    Duplicates(BTreeSet<K>),
    /// Undeclared inputs mapped to their direct consumers anywhere in the graph.
    Undefined(BTreeMap<K, BTreeSet<K>>),
    /// Exact cycle members anywhere in the graph, excluding blocked consumers.
    Cycles(BTreeSet<K>),
    /// All changed IDs that are undeclared in the graph.
    UnknownChanges(BTreeSet<K>),
    /// Affected task without a duration.
    Missing(K),
    /// Affected task whose finish exceeds the tick range.
    Overflow(K),
}

/// Plan directly from (task ID, prerequisite IDs) rows without durations.
/// Returns parallel layers of the changes and all their transitive consumers,
/// in ascending key order within each layer. Cached prerequisites do not
/// constrain the layers. Repeated prerequisites and changes count once. No
/// changes yields empty layers.
///
/// # Errors
/// Reports all duplicate record IDs first, then undefined inputs or exact cycle
/// members anywhere in the graph, then all unknown changes.
pub fn plan_records<K, Inputs>(
    records: impl IntoIterator<Item = (K, Inputs)>,
    changes: impl IntoIterator<Item = K>,
) -> Result<Vec<Vec<K>>, ChangeScheduleError<K>>
where
    K: Ord + Copy,
    Inputs: IntoIterator,
    Inputs::Item: Borrow<K>,
{
    let requires = record_graph(records)?;
    let affected = affected_graph(&requires, &changes.into_iter().collect())?;
    cycle_plan(&affected).map_err(graph_error)
}

/// Plan directly from (task ID, prerequisite IDs, duration) rows.
/// The caller chooses the changes. Repeated prerequisites and changes count once.
/// Cached tasks have no timing cost. Durations use one common unit.
///
/// # Errors
/// Returns all repeated task IDs before checking the graph. Otherwise reports
/// the same graph, change and timing errors as [`change_schedule`].
pub fn schedule_records<K, Inputs>(
    records: impl IntoIterator<Item = (K, Inputs, u64)>,
    changes: impl IntoIterator<Item = K>,
) -> Result<Schedule<K>, ChangeScheduleError<K>>
where
    K: Ord + Copy,
    Inputs: IntoIterator,
    Inputs::Item: Borrow<K>,
{
    let mut durations = BTreeMap::new();
    let requires = record_graph(records.into_iter().map(|(id, inputs, duration)| {
        durations.insert(id, duration);
        (id, inputs)
    }))?;
    change_schedule(&requires, &durations, &changes.into_iter().collect())
}

fn record_graph<K, Inputs>(
    records: impl IntoIterator<Item = (K, Inputs)>,
) -> Result<BTreeMap<K, BTreeSet<K>>, ChangeScheduleError<K>>
where
    K: Ord + Copy,
    Inputs: IntoIterator,
    Inputs::Item: Borrow<K>,
{
    let mut requires = BTreeMap::new();
    let mut duplicates = BTreeSet::new();
    for (id, inputs) in records {
        match requires.entry(id) {
            Entry::Occupied(_) => {
                duplicates.insert(id);
            }
            Entry::Vacant(entry) => {
                entry.insert(inputs.into_iter().map(|input| *input.borrow()).collect());
            }
        }
    }
    if !duplicates.is_empty() {
        return Err(ChangeScheduleError::Duplicates(duplicates));
    }
    Ok(requires)
}

/// Schedule the changes and all transitive consumers from tick zero, with
/// unlimited workers. Inputs outside that closure must already be current.
///
/// Layers, earliest timings, slack and project finish describe only the affected
/// work; durations of other tasks are ignored. No changes yields an empty schedule.
///
/// # Errors
/// Reports missing inputs before exact cycle members across the whole graph,
/// then unknown changes, then missing durations or overflow in affected layer
/// order and ascending key order within each layer.
pub fn change_schedule<K: Ord + Copy>(
    requires: &BTreeMap<K, BTreeSet<K>>,
    durations: &BTreeMap<K, u64>,
    changes: &BTreeSet<K>,
) -> Result<Schedule<K>, ChangeScheduleError<K>> {
    let affected = affected_graph(requires, changes)?;
    task_schedule(&affected, durations).map_err(|fault| match fault {
        ScheduleError::Undefined(inputs) => ChangeScheduleError::Undefined(inputs),
        ScheduleError::Cycles(tasks) => ChangeScheduleError::Cycles(tasks),
        ScheduleError::Missing(task) => ChangeScheduleError::Missing(task),
        ScheduleError::Overflow(task) => ChangeScheduleError::Overflow(task),
    })
}

fn graph_error<K>(fault: GraphFault<K>) -> ChangeScheduleError<K> {
    match fault {
        GraphFault::Missing(inputs) => ChangeScheduleError::Undefined(inputs),
        GraphFault::Cycles(tasks) => ChangeScheduleError::Cycles(tasks),
    }
}

fn affected_graph<K: Ord + Copy>(
    requires: &BTreeMap<K, BTreeSet<K>>,
    changes: &BTreeSet<K>,
) -> Result<BTreeMap<K, BTreeSet<K>>, ChangeScheduleError<K>> {
    cycle_plan(requires).map_err(graph_error)?;
    if changes.is_empty() {
        return Ok(BTreeMap::new());
    }
    let unknown: BTreeSet<_> = changes
        .iter()
        .copied()
        .filter(|id| !requires.contains_key(id))
        .collect();
    if !unknown.is_empty() {
        return Err(ChangeScheduleError::UnknownChanges(unknown));
    }

    let affected = affected_consumers(requires, changes.iter().copied());
    Ok(affected
        .iter()
        .map(|&task| {
            (
                task,
                requires[&task].intersection(&affected).copied().collect(),
            )
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plan_records_releases_changed_tasks_without_waiting_for_cached_chains() {
        let jobs = [
            ("join", vec!["late", "compile", "compile"]),
            ("late", vec!["cache-b"]),
            ("cache-b", vec!["cache-a"]),
            ("cache-a", vec![]),
            ("compile", vec!["cache-a", "cache-a"]),
        ];
        let rows = jobs.iter().map(|(id, inputs)| (*id, inputs));
        assert_eq!(
            plan_records(rows, ["late", "compile", "late"]),
            Ok(vec![vec!["compile", "late"], vec!["join"]])
        );
    }

    #[test]
    fn plan_records_reports_all_duplicates_before_other_errors() {
        let tasks = [7, 1, 7, 7, 1].map(|id| (id, [99]));
        assert_eq!(
            plan_records(tasks, [8]),
            Err(ChangeScheduleError::Duplicates(BTreeSet::from([1, 7])))
        );
    }

    #[test]
    fn plan_records_checks_cached_branches_before_unknown_changes() {
        let mut tasks = vec![
            (1, vec![]),
            (2, vec![3, 7]),
            (3, vec![2, 7]),
            (4, vec![2]),
            (5, vec![5]),
        ];
        let rows = tasks.iter().map(|(id, inputs)| (*id, inputs));
        assert_eq!(
            plan_records(rows, [1, 8]),
            Err(ChangeScheduleError::Undefined(BTreeMap::from([(
                7,
                BTreeSet::from([2, 3])
            )])))
        );
        tasks.push((7, vec![]));
        let rows = tasks.iter().map(|(id, inputs)| (*id, inputs));
        assert_eq!(
            plan_records(rows, []),
            Err(ChangeScheduleError::Cycles(BTreeSet::from([2, 3, 5])))
        );
        let rows = tasks.iter().map(|(id, inputs)| (*id, inputs));
        assert_eq!(
            plan_records(rows, [1, 8]),
            Err(ChangeScheduleError::Cycles(BTreeSet::from([2, 3, 5])))
        );
    }

    #[test]
    fn plan_records_reports_unknown_changes_and_accepts_empty_plans() {
        let tasks = [(1, Vec::<i32>::new())];
        assert_eq!(
            plan_records(tasks.iter().map(|(id, inputs)| (*id, inputs)), [1, 7, 8, 7]),
            Err(ChangeScheduleError::UnknownChanges(BTreeSet::from([7, 8])))
        );
        assert_eq!(plan_records(tasks, []), Ok(vec![]));
        let empty: [(i32, Vec<i32>); 0] = [];
        assert_eq!(plan_records(empty, []), Ok(vec![]));
    }

    #[test]
    fn borrowed_rows_skip_cached_cost_and_schedule_shared_consumers_once() {
        let jobs = [
            ("cache", vec![], u64::MAX),
            ("compile", vec!["cache", "cache"], 4),
            ("link", vec!["compile", "compile"], 2),
        ];
        let rows = jobs.iter().map(|(id, inputs, ticks)| (*id, inputs, *ticks));
        let plan = schedule_records(rows, ["compile", "compile"]).unwrap();

        assert_eq!(plan.layers, [vec!["compile"], vec!["link"]]);
        assert_eq!(plan.times["compile"].start, 0);
        assert_eq!(plan.finish, 6);
    }

    #[test]
    fn all_repeated_record_ids_precede_bad_edges_and_unknown_changes() {
        let tasks = [7, 1, 7, 7, 1].map(|id| (id, [99], 1));
        assert_eq!(
            schedule_records(tasks, [8]),
            Err(ChangeScheduleError::Duplicates(BTreeSet::from([1, 7])))
        );
    }

    #[test]
    fn records_validate_cached_branches_and_report_affected_overflow() {
        assert_eq!(
            schedule_records([(1, [2], 1), (2, [1], 1)], []),
            Err(ChangeScheduleError::Cycles(BTreeSet::from([1, 2])))
        );
        assert_eq!(
            schedule_records([(1, vec![], u64::MAX), (2, vec![1], 1)], [1]),
            Err(ChangeScheduleError::Overflow(2))
        );
    }

    #[test]
    fn cached_prerequisites_have_no_timing_or_layer_cost() {
        let graph = BTreeMap::from([
            (1, BTreeSet::new()),
            (2, BTreeSet::new()),
            (3, BTreeSet::from([2])),
            (5, BTreeSet::from([1, 9])),
            (6, BTreeSet::from([1])),
            (7, BTreeSet::new()),
            (9, BTreeSet::from([3])),
        ]);
        let durations = BTreeMap::from([(1, 2), (3, u64::MAX), (5, 0), (6, 1), (9, 7)]);
        let plan = change_schedule(&graph, &durations, &BTreeSet::from([1, 9])).unwrap();
        assert_eq!(plan.layers, [vec![1, 9], vec![5, 6]]);
        assert_eq!(plan.finish, 7);
        assert_eq!(
            plan.times,
            BTreeMap::from([
                (
                    1,
                    TaskTime {
                        start: 0,
                        finish: 2,
                        slack: 4
                    }
                ),
                (
                    5,
                    TaskTime {
                        start: 7,
                        finish: 7,
                        slack: 0
                    }
                ),
                (
                    6,
                    TaskTime {
                        start: 2,
                        finish: 3,
                        slack: 4
                    }
                ),
                (
                    9,
                    TaskTime {
                        start: 0,
                        finish: 7,
                        slack: 0
                    }
                ),
            ])
        );
    }

    #[test]
    fn malformed_unaffected_branches_fail_before_unknown_changes_or_durations() {
        let mut graph = BTreeMap::from([
            (1, BTreeSet::new()),
            (2, BTreeSet::from([3, 7])),
            (3, BTreeSet::from([2, 7])),
            (4, BTreeSet::from([2])),
            (5, BTreeSet::from([5])),
        ]);
        let changes = BTreeSet::from([1, 8]);
        assert_eq!(
            change_schedule(&graph, &BTreeMap::new(), &changes),
            Err(ChangeScheduleError::Undefined(BTreeMap::from([(
                7,
                BTreeSet::from([2, 3])
            )])))
        );
        graph.insert(7, BTreeSet::new());
        assert_eq!(
            change_schedule(&graph, &BTreeMap::new(), &changes),
            Err(ChangeScheduleError::Cycles(BTreeSet::from([2, 3, 5])))
        );
        assert_eq!(
            change_schedule(&graph, &BTreeMap::new(), &BTreeSet::new()),
            Err(ChangeScheduleError::Cycles(BTreeSet::from([2, 3, 5])))
        );
    }

    #[test]
    fn unknown_changes_are_reported_together_before_duration_errors() {
        let graph = BTreeMap::from([("known", BTreeSet::new())]);
        assert_eq!(
            change_schedule(
                &graph,
                &BTreeMap::new(),
                &BTreeSet::from(["known", "unknown", "absent"])
            ),
            Err(ChangeScheduleError::UnknownChanges(BTreeSet::from([
                "absent", "unknown"
            ])))
        );
    }

    #[test]
    fn no_changes_need_no_durations() {
        let graph = BTreeMap::from([(1, BTreeSet::new()), (2, BTreeSet::from([1]))]);
        let plan = change_schedule(&graph, &BTreeMap::new(), &BTreeSet::new()).unwrap();
        assert_eq!(
            plan,
            Schedule {
                layers: Vec::new(),
                times: BTreeMap::new(),
                finish: 0,
            }
        );
        assert_eq!(
            change_schedule(
                &BTreeMap::new(),
                &BTreeMap::from([(1, 10)]),
                &BTreeSet::new()
            ),
            Ok(plan)
        );
    }

    #[test]
    fn affected_duration_errors_follow_induced_layers_and_keys() {
        let graph = BTreeMap::from([
            (1, BTreeSet::new()),
            (2, BTreeSet::from([1])),
            (3, BTreeSet::from([1])),
            (4, BTreeSet::new()),
        ]);
        let changes = BTreeSet::from([1]);
        let mut durations = BTreeMap::from([(1, u64::MAX)]);
        assert_eq!(
            change_schedule(&graph, &durations, &changes),
            Err(ChangeScheduleError::Missing(2))
        );
        durations.insert(2, 1);
        assert_eq!(
            change_schedule(&graph, &durations, &changes),
            Err(ChangeScheduleError::Overflow(2))
        );
        durations.insert(2, 0);
        durations.insert(3, 0);
        let plan = change_schedule(&graph, &durations, &changes).unwrap();
        assert_eq!(plan.finish, u64::MAX);
        assert_eq!(plan.times[&2].start, u64::MAX);
        assert_eq!(plan.times[&3].slack, 0);
    }
}
