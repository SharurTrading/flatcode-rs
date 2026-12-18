//! A lazy schedule of cumulative retry offsets under count and time limits.

/// Returns relative tick offsets from the start of the retry schedule.
///
/// The first delay is the smaller of the initial and maximum delays. Each
/// subsequent delay doubles, capped at the maximum. Retries are yielded up to
/// the configured count and inclusive time budget, stopping at overflow.
/// Zero initial or maximum delay yields immediate retries at offset zero,
/// still limited by the retry count. A zero count yields no retries.
///
/// For example, `retry_plan(10, 25, 5, 55)` yields offsets 10, 30 and 55.
/// The caller is responsible for scheduling operations at these offsets.
pub fn retry_plan(
    initial_ticks: u64,
    max_delay_ticks: u64,
    max_retries: u32,
    budget_ticks: u64,
) -> impl Iterator<Item = u64> {
    (0..max_retries)
        .scan(
            (0_u64, initial_ticks.min(max_delay_ticks)),
            move |(elapsed_ticks, delay_ticks), _| {
                let next_tick = elapsed_ticks.checked_add(*delay_ticks)?;
                if next_tick > budget_ticks {
                    return None;
                }
                *elapsed_ticks = next_tick;
                *delay_ticks = delay_ticks.saturating_mul(2).min(max_delay_ticks);
                Some(next_tick)
            },
        )
        .fuse()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plans_retries_with_delay_count_and_time_caps() {
        assert_eq!(retry_plan(10, 25, 5, 55).collect::<Vec<_>>(), [10, 30, 55]);
        assert_eq!(retry_plan(10, 25, 5, 54).collect::<Vec<_>>(), [10, 30]);
        assert_eq!(retry_plan(10, 25, 2, 100).collect::<Vec<_>>(), [10, 30]);
        assert_eq!(retry_plan(10, 3, 4, 12).collect::<Vec<_>>(), [3, 6, 9, 12]);
        assert_eq!(retry_plan(10, 25, 0, 100).next(), None);
        assert_eq!(retry_plan(10, 25, 2, 0).next(), None);
        assert_eq!(retry_plan(0, 25, 3, 0).collect::<Vec<_>>(), [0, 0, 0]);
        assert_eq!(retry_plan(10, 0, 3, 0).collect::<Vec<_>>(), [0, 0, 0]);
        assert_eq!(
            retry_plan(0, 0, u32::MAX, 0).take(2).collect::<Vec<_>>(),
            [0, 0]
        );
    }

    #[test]
    fn stops_permanently_at_maximum_elapsed_tick() {
        let mut extreme = retry_plan(u64::MAX, u64::MAX, 3, u64::MAX);
        assert_eq!(extreme.next(), Some(u64::MAX));
        assert_eq!(extreme.next(), None);
        assert_eq!(extreme.next(), None);
        let mut full_range = retry_plan(1, u64::MAX, u32::MAX, u64::MAX);
        assert_eq!(full_range.nth(63), Some(u64::MAX));
        assert_eq!(full_range.next(), None);
    }
}
