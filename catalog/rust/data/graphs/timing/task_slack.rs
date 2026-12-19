//! Total scheduling slack.

use crate::{
    critical_path::{TimingError, critical_path},
    reverse_dependencies::reverse_dependencies,
};
use std::collections::{BTreeMap, BTreeSet};
/// Calculate how far each task can slip without delaying the project finish.
/// All tasks start as early as possible with unlimited workers and fixed durations. Zero slack identifies critical tasks.
///
/// # Errors
/// Rejects invalid plans, missing durations or an overflowing project length.
pub fn task_slack<K: Ord + Copy>(
    requires: &BTreeMap<K, BTreeSet<K>>,
    ticks: &BTreeMap<K, u64>,
) -> Result<BTreeMap<K, u64>, TimingError<K>> {
    let finish = critical_path(requires, ticks)?;
    let remaining = critical_path(&reverse_dependencies(requires), ticks)?;
    let deadline = finish.values().copied().max().unwrap_or_default();
    Ok(finish
        .into_iter()
        .map(|(node, end)| {
            let start = end.saturating_sub(ticks[&node]);
            (
                node,
                deadline
                    .saturating_sub(remaining[&node])
                    .saturating_sub(start),
            )
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shorter_parallel_branch_can_slip_until_the_join() {
        let edges = BTreeMap::from([
            (1, BTreeSet::new()),
            (2, BTreeSet::new()),
            (3, BTreeSet::from([1, 2])),
        ]);
        let costs = BTreeMap::from([(1, 2), (2, 5), (3, 7)]);
        assert_eq!(
            task_slack(&edges, &costs),
            Ok(BTreeMap::from([(1, 3), (2, 0), (3, 0)]))
        );
    }

    #[test]
    fn reports_a_missing_duration_before_producing_slack() {
        assert_eq!(
            task_slack(&BTreeMap::from([(1, BTreeSet::new())]), &BTreeMap::new()),
            Err(TimingError::Missing(1))
        );
    }
}
