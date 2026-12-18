//! Absolute retry timestamps under count and elapsed-time limits.

use crate::retry_plan::retry_plan;

/// Returns lazy absolute timestamps for a capped exponential retry schedule.
///
/// Each relative offset from [`retry_plan`] is added to `start_tick`. The
/// elapsed-time budget includes its endpoint, and the iteration ends at the
/// first timestamp that cannot be represented as a `u64`. Zero delays yield
/// repeated timestamps at `start_tick`, subject to the retry count.
pub fn retry_times(
    start_tick: u64,
    initial_ticks: u64,
    max_delay_ticks: u64,
    max_retries: u32,
    budget_ticks: u64,
) -> impl Iterator<Item = u64> {
    retry_plan(initial_ticks, max_delay_ticks, max_retries, budget_ticks)
        .map_while(move |offset_ticks| start_tick.checked_add(offset_ticks))
        .fuse()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn schedules_at_absolute_ticks_with_caps_and_zero_delay() {
        assert_eq!(
            retry_times(100, 10, 25, 5, 55).collect::<Vec<_>>(),
            [110, 130, 155]
        );
        assert_eq!(
            retry_times(100, 10, 25, 5, 54).collect::<Vec<_>>(),
            [110, 130]
        );
        assert_eq!(
            retry_times(100, 10, 3, 4, 12).collect::<Vec<_>>(),
            [103, 106, 109, 112]
        );
        assert_eq!(retry_times(100, 10, 25, 0, 100).next(), None);
        assert_eq!(retry_times(100, 10, 25, 2, 0).next(), None);
        assert_eq!(
            retry_times(100, 0, 25, 3, 0).collect::<Vec<_>>(),
            [100, 100, 100]
        );
        assert_eq!(
            retry_times(u64::MAX, 10, 0, 3, 0).collect::<Vec<_>>(),
            [u64::MAX; 3]
        );
        assert_eq!(
            retry_times(100, 0, 25, u32::MAX, 0)
                .take(2)
                .collect::<Vec<_>>(),
            [100, 100]
        );
    }

    #[test]
    fn stops_at_absolute_time_overflow() {
        let mut at_limit = retry_times(u64::MAX.saturating_sub(3), 1, 2, 5, u64::MAX);
        assert_eq!(at_limit.next(), Some(u64::MAX.saturating_sub(2)));
        assert_eq!(at_limit.next(), Some(u64::MAX));
        assert_eq!(at_limit.next(), None);
        assert_eq!(at_limit.next(), None);
        let mut overflow = retry_times(u64::MAX, 1, 2, 5, u64::MAX);
        assert_eq!(overflow.next(), None);
        assert_eq!(overflow.next(), None);
        assert_eq!(
            retry_times(0, u64::MAX, u64::MAX, 2, u64::MAX).collect::<Vec<_>>(),
            [u64::MAX]
        );
    }

    #[test]
    fn matches_wide_integer_reference_across_small_input_ranges() {
        for start_tick in [0, 9, u64::MAX.saturating_sub(5), u64::MAX] {
            for initial_ticks in 0..=4 {
                for max_delay_ticks in 0..=4 {
                    for max_retries in 0..=5 {
                        for budget_ticks in 0..=12 {
                            let expected: Vec<_> = (1..=max_retries)
                                .map(|count| {
                                    (0..count)
                                        .map(|index| {
                                            u128::from(initial_ticks)
                                                .saturating_mul(2_u128.pow(index))
                                                .min(u128::from(max_delay_ticks))
                                        })
                                        .sum::<u128>()
                                })
                                .take_while(|&offset_ticks| {
                                    offset_ticks <= u128::from(budget_ticks)
                                })
                                .map_while(|offset_ticks| {
                                    u64::try_from(
                                        u128::from(start_tick).saturating_add(offset_ticks),
                                    )
                                    .ok()
                                })
                                .collect();
                            assert_eq!(
                                retry_times(
                                    start_tick,
                                    initial_ticks,
                                    max_delay_ticks,
                                    max_retries,
                                    budget_ticks
                                )
                                .collect::<Vec<_>>(),
                                expected
                            );
                        }
                    }
                }
            }
        }
    }
}
