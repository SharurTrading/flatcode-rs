//! Critical path duration.

use std::collections::{BTreeMap, BTreeSet};

use crate::dependency_layers::{PlanError, dependency_layers};
/// Failure to schedule the requested task durations.
#[derive(Debug, PartialEq, Eq)]
pub enum TimingError<K> {
    /// The task graph is invalid.
    Plan(PlanError<K>),
    /// A required task duration is absent.
    Missing(K),
    /// The finish time exceeds the tick range.
    Overflow(K),
}
/// Returns each earliest finish time, relative to tick zero.
///
/// # Errors
/// Rejects invalid graphs, missing durations and overflow.
pub fn critical_path<K: Ord + Copy>(
    requires: &BTreeMap<K, BTreeSet<K>>,
    ticks: &BTreeMap<K, u64>,
) -> Result<BTreeMap<K, u64>, TimingError<K>> {
    let mut finish = BTreeMap::new();
    for task in dependency_layers(requires)
        .map_err(TimingError::Plan)?
        .into_iter()
        .flatten()
    {
        let start = requires
            .get(&task)
            .into_iter()
            .flatten()
            .filter_map(|id| finish.get(id))
            .copied()
            .max()
            .unwrap_or(0u64);
        let duration = ticks.get(&task).ok_or(TimingError::Missing(task))?;
        finish.insert(
            task,
            start
                .checked_add(*duration)
                .ok_or(TimingError::Overflow(task))?,
        );
    }
    Ok(finish)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sums_longest_prerequisite_chain() {
        let edges = BTreeMap::from([
            (1, BTreeSet::new()),
            (2, BTreeSet::from([1])),
            (3, BTreeSet::from([1])),
            (4, BTreeSet::from([2, 3])),
            (5, BTreeSet::new()),
        ]);

        let times = BTreeMap::from([(1, 2), (2, 8), (3, 9), (4, 3), (5, 0)]);
        assert_eq!(
            critical_path(&edges, &times)
                .expect("every task has a valid duration")
                .get(&4),
            Some(&14)
        );
    }

    #[test]
    fn reports_duration_overflow_and_missing_duration() {
        let edges = BTreeMap::from([
            (1, BTreeSet::new()),
            (2, BTreeSet::from([1])),
            (3, BTreeSet::from([1])),
            (4, BTreeSet::from([2, 3])),
            (5, BTreeSet::new()),
        ]);

        let mut times = BTreeMap::from([(1, 2), (2, 8), (3, 9), (4, 3), (5, 0)]);
        times.insert(3, u64::MAX);
        assert_eq!(critical_path(&edges, &times), Err(TimingError::Overflow(3)));
        times.remove(&1);
        assert_eq!(critical_path(&edges, &times), Err(TimingError::Missing(1)));
    }
}
