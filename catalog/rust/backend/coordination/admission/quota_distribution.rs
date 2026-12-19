//! Distribute capacity using equal-share allocation and deterministic remainder.
/// Returns grants in input order, each at most its demand. Redistributes
/// unused shares from small demands and gives remainder units in input order.
#[must_use]
pub fn quota_distribution(demands: &[u64], capacity: u64) -> Vec<u64> {
    let mut grants = vec![0; demands.len()];
    let mut remaining = capacity;
    let mut pending: Vec<_> = demands
        .iter()
        .enumerate()
        .filter(|(_, demand)| **demand > 0)
        .map(|(index, _)| index)
        .collect();
    while remaining > 0 && !pending.is_empty() {
        let count = u64::try_from(pending.len()).unwrap_or(u64::MAX);
        let share = remaining.checked_div(count).unwrap_or(0).max(1);
        pending.retain(|&index| {
            let Some(grant) = grants.get_mut(index) else {
                return false;
            };
            let Some(demand) = demands.get(index) else {
                return false;
            };
            let additional = demand.saturating_sub(*grant).min(share).min(remaining);
            *grant = grant.saturating_add(additional);
            remaining = remaining.saturating_sub(additional);
            *grant < *demand
        });
    }
    grants
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn redistributes_unused_share_to_larger_demands() {
        assert_eq!(quota_distribution(&[1, 4, 9], 9), vec![1, 4, 4]);
    }
    #[test]
    fn distributes_remainder_in_input_order_and_handles_zero_budget() {
        assert_eq!(quota_distribution(&[5, 5, 5], 5), vec![2, 2, 1]);
        assert_eq!(quota_distribution(&[0, 9], 0), vec![0, 0]);
    }
    #[test]
    fn excess_capacity_does_not_overgrant_demand_or_overflow() {
        assert_eq!(quota_distribution(&[1, 2], u64::MAX), vec![1, 2]);
        assert_eq!(quota_distribution(&[u64::MAX], u64::MAX), vec![u64::MAX]);
        assert_eq!(quota_distribution(&[], 1), Vec::<u64>::new());
    }
    #[test]
    fn allocation_matches_small_unit_by_unit_reference() {
        for first in 0..5 {
            for second in 0..5 {
                for third in 0..5 {
                    let demands = [first, second, third];
                    for capacity in 0..15 {
                        let mut expected = vec![0u64; 3];
                        for _ in 0..capacity {
                            let Some((_, grant)) = expected
                                .iter_mut()
                                .enumerate()
                                .filter(|(index, grant)| {
                                    demands.get(*index).is_some_and(|demand| **grant < *demand)
                                })
                                .min_by_key(|(_, grant)| **grant)
                            else {
                                break;
                            };
                            *grant = grant.saturating_add(1);
                        }
                        assert_eq!(quota_distribution(&demands, capacity), expected);
                    }
                }
            }
        }
    }
}
