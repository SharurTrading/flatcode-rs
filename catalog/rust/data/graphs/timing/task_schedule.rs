//! Parallel task timings from a single dependency plan.

use crate::cycle_plan::{GraphFault, cycle_plan};
use std::collections::{BTreeMap, BTreeSet};

/// Earliest execution interval and room to delay it without moving project finish.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TaskTime {
    /// Earliest starting tick, inclusive.
    pub start: u64,
    /// Earliest finishing tick, exclusive.
    pub finish: u64,
    /// Difference between the latest and earliest start.
    pub slack: u64,
}

/// A plan for unlimited workers with no delay between dependent tasks.
#[derive(Debug, PartialEq, Eq)]
pub struct Schedule<K> {
    /// Topological waves in ascending key order within each wave.
    pub layers: Vec<Vec<K>>,
    /// One timing per task, including zero-duration tasks.
    pub times: BTreeMap<K, TaskTime>,
    /// Earliest project finish, zero for an empty plan.
    pub finish: u64,
}

/// The first obstacle to producing a complete schedule.
#[derive(Debug, PartialEq, Eq)]
pub enum ScheduleError<K> {
    /// Undeclared prerequisites mapped to direct consumers.
    Undefined(BTreeMap<K, BTreeSet<K>>),
    /// Exact cycle members, excluding downstream tasks.
    Cycles(BTreeSet<K>),
    /// Task without a duration.
    Missing(K),
    /// Task whose finish exceeds the tick range.
    Overflow(K),
}

/// Schedule a dependency graph from tick zero. Extra durations are ignored.
/// Layers describe dependencies. Tasks need only wait for their own inputs.
///
/// # Errors
/// Undefined inputs precede cycles. Then the first missing duration or overflow
/// wins in layer order, breaking ties by ascending key.
///
/// # Panics
/// Only if the dependency planner violates topological order or an internal
/// timing bound is inconsistent with the earliest feasible schedule.
pub fn task_schedule<K: Ord + Copy>(
    requires: &BTreeMap<K, BTreeSet<K>>,
    durations: &BTreeMap<K, u64>,
) -> Result<Schedule<K>, ScheduleError<K>> {
    let layers = cycle_plan(requires).map_err(|fault| match fault {
        GraphFault::Missing(inputs) => ScheduleError::Undefined(inputs),
        GraphFault::Cycles(tasks) => ScheduleError::Cycles(tasks),
    })?;
    let mut times = BTreeMap::<K, TaskTime>::new();
    let mut finish = 0;
    for &task in layers.iter().flatten() {
        let start = requires[&task]
            .iter()
            .map(|input| times[input].finish)
            .max()
            .unwrap_or_default();
        let duration = durations.get(&task).ok_or(ScheduleError::Missing(task))?;
        let end = start
            .checked_add(*duration)
            .ok_or(ScheduleError::Overflow(task))?;
        finish = finish.max(end);
        times.insert(
            task,
            TaskTime {
                start,
                finish: end,
                slack: 0,
            },
        );
    }

    // Each consumer sets an upper bound on when its inputs can finish.
    let mut latest_finish = BTreeMap::new();
    for &task in layers.iter().rev().flatten() {
        let deadline = latest_finish.remove(&task).unwrap_or(finish);
        let time = times
            .get_mut(&task)
            .expect("every scheduled task has a time");
        time.slack = deadline
            .checked_sub(time.finish)
            .expect("the earliest schedule meets every latest finish");
        let latest_start = time
            .start
            .checked_add(time.slack)
            .expect("latest start cannot exceed the project finish");
        for &input in &requires[&task] {
            let bound = latest_finish.entry(input).or_insert(finish);
            *bound = (*bound).min(latest_start);
        }
    }
    Ok(Schedule {
        layers,
        times,
        finish,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_tightest_consumer_limits_slack_even_with_a_longer_independent_task() {
        let graph = BTreeMap::from([
            ("prepare", BTreeSet::new()),
            ("pack", BTreeSet::from(["prepare"])),
            ("label", BTreeSet::from(["prepare"])),
            ("inspect", BTreeSet::new()),
        ]);
        let durations =
            BTreeMap::from([("prepare", 2), ("pack", 5), ("label", 1), ("inspect", 10)]);
        let plan = task_schedule(&graph, &durations).unwrap();
        assert_eq!(plan.finish, 10);
        assert_eq!(
            plan.layers,
            [vec!["inspect", "prepare"], vec!["label", "pack"]]
        );
        assert_eq!(
            plan.times["prepare"],
            TaskTime {
                start: 0,
                finish: 2,
                slack: 3
            }
        );
        assert_eq!(
            plan.times["pack"],
            TaskTime {
                start: 2,
                finish: 7,
                slack: 3
            }
        );
        assert_eq!(plan.times["label"].slack, 7);
        assert_eq!(plan.times["inspect"].slack, 0);
    }

    #[test]
    fn a_zero_duration_join_waits_for_the_last_input_at_the_tick_limit() {
        let graph = BTreeMap::from([
            (1, BTreeSet::new()),
            (2, BTreeSet::new()),
            (3, BTreeSet::from([1, 2])),
        ]);
        let durations = BTreeMap::from([(1, 0), (2, u64::MAX), (3, 0)]);
        let plan = task_schedule(&graph, &durations).unwrap();
        assert_eq!(plan.times[&1].slack, u64::MAX);
        assert_eq!(
            plan.times[&3],
            TaskTime {
                start: u64::MAX,
                finish: u64::MAX,
                slack: 0
            }
        );
    }

    #[test]
    fn unused_durations_do_not_extend_an_empty_project() {
        let plan = task_schedule(&BTreeMap::new(), &BTreeMap::from([(1, 10)])).unwrap();
        assert_eq!(plan.layers, Vec::<Vec<i32>>::new());
        assert_eq!(plan.times, BTreeMap::new());
        assert_eq!(plan.finish, 0);
    }

    #[test]
    fn undefined_inputs_precede_cycles_and_report_their_consumers() {
        let graph = BTreeMap::from([(1, BTreeSet::from([1, 2]))]);
        assert_eq!(
            task_schedule(&graph, &BTreeMap::new()),
            Err(ScheduleError::Undefined(BTreeMap::from([(
                2,
                BTreeSet::from([1])
            )])))
        );
    }

    #[test]
    fn cycles_precede_missing_durations_and_exclude_blocked_consumers() {
        let graph = BTreeMap::from([(1, BTreeSet::from([1])), (2, BTreeSet::from([1]))]);
        assert_eq!(
            task_schedule(&graph, &BTreeMap::new()),
            Err(ScheduleError::Cycles(BTreeSet::from([1])))
        );
    }

    #[test]
    fn duration_errors_follow_layers_then_keys() {
        let graph = BTreeMap::from([
            (1, BTreeSet::from([2])),
            (2, BTreeSet::from([4])),
            (3, BTreeSet::from([4])),
            (4, BTreeSet::new()),
        ]);
        let mut durations = BTreeMap::from([(4, u64::MAX)]);
        assert_eq!(
            task_schedule(&graph, &durations),
            Err(ScheduleError::Missing(2))
        );
        durations.insert(2, 1);
        assert_eq!(
            task_schedule(&graph, &durations),
            Err(ScheduleError::Overflow(2))
        );
    }
}
