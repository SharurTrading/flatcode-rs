//! Capacity-aware placement by projected utilization.
use std::num::NonZeroU64;

/// Selects the least utilized worker after adding `cost`.
/// Workers are (used units, capacity units). Infeasible workers are skipped.
/// Input order breaks ties.
#[must_use]
pub fn least_loaded_worker(workers: &[(u64, NonZeroU64)], cost: NonZeroU64) -> Option<usize> {
    workers
        .iter()
        .enumerate()
        .filter_map(|(index, &(used, capacity))| {
            let projected = used.checked_add(cost.get())?;
            (projected <= capacity.get()).then_some((index, projected, capacity.get()))
        })
        .min_by(|left, right| {
            u128::from(left.1)
                .saturating_mul(u128::from(right.2))
                .cmp(&u128::from(right.1).saturating_mul(u128::from(left.2)))
        })
        .map(|(index, _, _)| index)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn accounts_for_capacity_and_projected_cost() {
        let workers = [
            (2, NonZeroU64::new(4).expect("capacity")),
            (5, NonZeroU64::new(20).expect("capacity")),
        ];
        assert_eq!(least_loaded_worker(&workers, NonZeroU64::MIN), Some(1));
    }
    #[test]
    fn breaks_equal_utilization_ties_by_input_order() {
        let workers = [(0, NonZeroU64::MIN); 2];
        assert_eq!(least_loaded_worker(&workers, NonZeroU64::MIN), Some(0));
    }
    #[test]
    fn skips_overflow_and_insufficient_capacity() {
        let workers = [(u64::MAX, NonZeroU64::MAX), (1, NonZeroU64::MIN)];
        assert_eq!(least_loaded_worker(&workers, NonZeroU64::MIN), None);
        assert_eq!(least_loaded_worker(&[], NonZeroU64::MIN), None);
    }
}
