//! Earliest task start and finish.

use crate::critical_path::{TimingError, critical_path};
use std::{
    collections::{BTreeMap, BTreeSet},
    ops::Range,
};
/// Compute a half-open execution window per task using the longest prerequisite time.
/// Tick zero origin and unlimited workers. Zero duration gives an empty window.
///
/// # Errors
/// Graph errors take precedence. The first missing duration or overflow is
/// reported in dependency layer order, then by ascending task ID within a layer.
pub fn task_windows<K: Ord + Copy>(
    requires: &BTreeMap<K, BTreeSet<K>>,
    ticks: &BTreeMap<K, u64>,
) -> Result<BTreeMap<K, Range<u64>>, TimingError<K>> {
    let finish = critical_path(requires, ticks)?;
    Ok(finish
        .into_iter()
        .map(|(task, end)| (task, end.saturating_sub(ticks[&task])..end))
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uses_the_last_finishing_parent_even_for_a_zero_length_milestone() {
        let edges = BTreeMap::from([
            (1, BTreeSet::new()),
            (2, BTreeSet::new()),
            (3, BTreeSet::from([1, 2])),
        ]);
        let costs = BTreeMap::from([(1, 5), (2, 3), (3, 0)]);
        assert_eq!(
            task_windows(&edges, &costs),
            Ok(BTreeMap::from([(1, 0..5), (2, 0..3), (3, 5..5)]))
        );
    }

    #[test]
    fn a_duration_that_crosses_the_tick_limit_fails() {
        let edges = BTreeMap::from([(1, BTreeSet::new()), (2, BTreeSet::from([1]))]);
        assert_eq!(
            task_windows(&edges, &BTreeMap::from([(1, u64::MAX), (2, 1)])),
            Err(TimingError::Overflow(2))
        );
    }

    #[test]
    fn reports_the_first_overflow_by_layer_then_task_id() {
        let requires = BTreeMap::from([
            (10, BTreeSet::new()),
            (20, BTreeSet::from([10])),
            (30, BTreeSet::from([10])),
            (40, BTreeSet::from([10])),
            (1, BTreeSet::from([20])),
        ]);
        let ticks = BTreeMap::from([(10, u64::MAX), (20, 0), (30, 1), (40, 1), (1, 1)]);
        assert_eq!(
            task_windows(&requires, &ticks),
            Err(TimingError::Overflow(30))
        );
    }
}
