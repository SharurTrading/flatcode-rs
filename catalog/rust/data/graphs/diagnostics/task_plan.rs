//! Parallel plan from task records.

use crate::{
    cycle_plan::{GraphFault, cycle_plan},
    dependency_rows::dependency_rows,
};
use std::collections::BTreeSet;
/// A task list cannot be planned unambiguously.
#[derive(Debug, PartialEq, Eq)]
pub enum TaskFault<K> {
    /// More than one definition for an ID.
    Duplicate(BTreeSet<K>),
    /// Missing inputs or actual cycles.
    Graph(GraphFault<K>),
}
/// Validate task identities and references, then schedule dependency waves or report exact cycles.
/// Check duplicates first, then missing inputs, then cycle membership. Stable ascending IDs within waves.
///
/// # Errors
/// Returns `TaskFault` at the first failing validation stage.
pub fn task_plan<T, K: Ord + Copy, I: IntoIterator<Item = K>>(
    rows: &[T],
    id: impl Fn(&T) -> K,
    inputs: impl Fn(&T) -> I,
) -> Result<Vec<Vec<K>>, TaskFault<K>> {
    let graph = dependency_rows(rows, id, inputs).map_err(TaskFault::Duplicate)?;
    cycle_plan(&graph).map_err(TaskFault::Graph)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn schedules_tasks_from_unordered_records() {
        let rows = [(3, Some(1)), (2, None), (1, None)];
        assert_eq!(
            task_plan(&rows, |r| r.0, |r| r.1),
            Ok(vec![vec![1, 2], vec![3]])
        );
    }

    #[test]
    fn duplicate_ids_take_precedence_over_missing_references() {
        assert_eq!(
            task_plan(&[1, 1], |r| *r, |_| [9]),
            Err(TaskFault::Duplicate(BTreeSet::from([1])))
        );
    }

    #[test]
    fn separates_the_cycle_from_blocked_consumers() {
        let tasks = [(1, 2), (2, 1), (3, 2)];
        assert_eq!(
            task_plan(&tasks, |r| r.0, |r| [r.1]),
            Err(TaskFault::Graph(GraphFault::Cycles(BTreeSet::from([1, 2]))))
        );
    }
}
