//! Reclaim capacity by interrupting strictly lower-priority work.
use std::num::NonZeroU64;

/// Plans a smallest-count set of candidate indexes, preferring greater freed
/// capacity and then input order. Jobs contain (priority, reclaimable units).
/// Returns `None` if eligible capacity cannot cover the need.
#[must_use]
pub fn preemption_candidates(
    jobs: &[(u64, NonZeroU64)],
    priority: u64,
    needed: u64,
) -> Option<Vec<usize>> {
    let mut eligible: Vec<_> = jobs
        .iter()
        .enumerate()
        .filter(|(_, (existing, _))| *existing < priority)
        .collect();
    eligible.sort_by_key(|(_, (_, units))| std::cmp::Reverse(*units));
    let mut selected = Vec::new();
    let mut remaining = needed;
    for (index, (_, units)) in eligible {
        if remaining == 0 {
            break;
        }
        selected.push(index);
        remaining = remaining.saturating_sub(units.get());
    }
    (remaining == 0).then_some(selected)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn frees_capacity_with_fewest_eligible_jobs() {
        let jobs = [
            (1, NonZeroU64::MIN),
            (1, NonZeroU64::new(4).expect("units")),
            (9, NonZeroU64::MAX),
        ];
        assert_eq!(preemption_candidates(&jobs, 5, 4), Some(vec![1]));
    }
    #[test]
    fn zero_need_never_stops_a_job() {
        assert_eq!(
            preemption_candidates(&[(1, NonZeroU64::MIN)], 2, 0),
            Some(vec![])
        );
    }
    #[test]
    fn equal_priority_and_insufficient_capacity_cannot_satisfy_request() {
        let jobs = [(1, NonZeroU64::MIN), (2, NonZeroU64::MAX)];
        assert_eq!(preemption_candidates(&jobs, 2, 2), None);
    }
}
