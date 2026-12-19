//! Maximal contiguous cost windows under a fixed budget.

use std::ops::Range;
/// Returns the maximal budget-fitting range beginning at every input position.
#[must_use]
pub fn budget_windows(costs: &[u64], budget: u64) -> Vec<Range<usize>> {
    let mut end = 0;
    let mut remaining = budget;
    let mut result = Vec::new();
    for (start, &cost) in costs.iter().enumerate() {
        while let Some(&next) = costs.get(end) {
            let Some(after) = remaining.checked_sub(next) else {
                break;
            };
            remaining = after;
            end = end.saturating_add(1);
        }
        result.push(start..end);
        if start == end {
            end = end.saturating_add(1);
        } else {
            remaining = remaining.saturating_add(cost);
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_maximal_ranges_including_zero_costs() {
        assert_eq!(
            budget_windows(&[2, 0, 3, 1], 3),
            vec![0..2, 1..3, 2..3, 3..4]
        );
    }

    #[test]
    fn reports_empty_window_for_oversized_item() {
        assert_eq!(budget_windows(&[5, 1], 1), vec![0..0, 1..2]);
    }

    #[test]
    fn maximum_budget_does_not_wrap() {
        assert_eq!(budget_windows(&[u64::MAX, 1], u64::MAX), vec![0..1, 1..2]);
    }

    #[test]
    fn finds_same_maximal_ranges_as_direct_search_for_small_costs() {
        for first in 0..=3_u64 {
            for second in 0..=3_u64 {
                for third in 0..=3_u64 {
                    let costs = [first, second, third];
                    for budget in 0..=6 {
                        let expected: Vec<_> = (0..costs.len())
                            .map(|start| {
                                let end = (start..=costs.len())
                                    .rev()
                                    .find(|&end| costs[start..end].iter().sum::<u64>() <= budget)
                                    .expect("empty range fits");
                                start..end
                            })
                            .collect();
                        assert_eq!(budget_windows(&costs, budget), expected);
                    }
                }
            }
        }
    }
}
