//! A lazy schedule of cumulative retry offsets under count and time limits.

/// Returns relative millisecond offsets from the start of the retry schedule.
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
    initial_ms: u64,
    max_delay_ms: u64,
    max_retries: u32,
    budget_ms: u64,
) -> impl Iterator<Item = u64> {
    (0..max_retries)
        .scan(
            (0_u64, initial_ms.min(max_delay_ms)),
            move |(elapsed_ms, delay_ms), _| {
                let next_ms = elapsed_ms.checked_add(*delay_ms)?;
                if next_ms > budget_ms {
                    return None;
                }
                *elapsed_ms = next_ms;
                *delay_ms = delay_ms.saturating_mul(2).min(max_delay_ms);
                Some(next_ms)
            },
        )
        .fuse()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn contract() {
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

        let mut extreme = retry_plan(u64::MAX, u64::MAX, 3, u64::MAX);
        assert_eq!(extreme.next(), Some(u64::MAX));
        assert_eq!(extreme.next(), None);
        assert_eq!(extreme.next(), None);
        let mut full_range = retry_plan(1, u64::MAX, u32::MAX, u64::MAX);
        assert_eq!(full_range.nth(63), Some(u64::MAX));
        assert_eq!(full_range.next(), None);
    }
}
