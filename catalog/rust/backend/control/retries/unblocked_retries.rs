//! An absolute retry schedule filtered by half-open blackout intervals.

use std::ops::Range;

use crate::{
    merge_ranges::{InvalidRange, merge_ranges},
    retry_times::retry_times,
};

/// Returns absolute retry timestamps outside every supplied blackout interval.
///
/// Intervals are absolute tick ranges on the same timeline as `start_tick`.
/// They may be unordered, overlapping, touching or empty. A timestamp equal to
/// a range's start is blocked, whereas one equal to its end is outside that
/// range. Blocked retries consume their original positions in the schedule,
/// leaving all surviving timestamps, retry limits and time limits unchanged.
/// The returned iterator owns the merged intervals and generates retries lazily.
///
/// # Errors
///
/// Returns [`InvalidRange`] if any interval's start exceeds its end, regardless
/// of whether the interval intersects the schedule or any retries are available.
pub fn unblocked_retries(
    start_tick: u64,
    initial_ticks: u64,
    max_delay_ticks: u64,
    max_retries: u32,
    budget_ticks: u64,
    blocked: &[Range<u64>],
) -> Result<impl Iterator<Item = u64> + use<>, InvalidRange> {
    let blocked = merge_ranges(blocked)?;
    let is_blocked = move |retry_tick: &u64| {
        blocked
            .get(blocked.partition_point(|range| range.end <= *retry_tick))
            .is_some_and(|range| range.contains(retry_tick))
    };

    // Zero-delay schedules repeat a single timestamp for every retry.
    let max_retries = if initial_ticks.min(max_delay_ticks) == 0 && is_blocked(&start_tick) {
        0
    } else {
        max_retries
    };
    Ok(retry_times(
        start_tick,
        initial_ticks,
        max_delay_ticks,
        max_retries,
        budget_ticks,
    )
    .filter(move |retry_tick| !is_blocked(retry_tick)))
}

#[cfg(test)]
mod tests {
    use std::slice::from_ref;

    use super::*;

    #[test]
    fn filters_retries_inside_half_open_ranges() -> Result<(), InvalidRange> {
        assert_eq!(
            unblocked_retries(100, 10, 25, 5, 55, &[])?.collect::<Vec<_>>(),
            [110, 130, 155]
        );
        let remaining = unblocked_retries(
            100,
            10,
            25,
            5,
            55,
            &[150..155, 109..110, 120..140, 130..145, 140..150, 155..155],
        )?;
        assert_eq!(remaining.collect::<Vec<_>>(), [110, 155]);
        assert_eq!(
            unblocked_retries(100, 10, 25, 2, 100, from_ref(&(110..120)))?.collect::<Vec<_>>(),
            [130]
        );
        assert_eq!(
            unblocked_retries(100, 10, 25, 5, 54, from_ref(&(100..131)))?.next(),
            None
        );
        Ok(())
    }

    #[test]
    fn rejects_reversed_ranges_even_without_retries() {
        let invalid = Range { start: 5, end: 4 };
        assert!(matches!(
            unblocked_retries(100, 10, 25, 0, 0, &[invalid]),
            Err(InvalidRange)
        ));
        let invalid = Range {
            start: 200,
            end: 199,
        };
        assert!(matches!(
            unblocked_retries(100, 10, 25, 5, 55, &[0..100, invalid]),
            Err(InvalidRange)
        ));
    }

    #[test]
    fn zero_delay_retries_are_all_blocked_or_all_available() -> Result<(), InvalidRange> {
        for (initial_ticks, max_delay_ticks) in [(0, 5), (5, 0), (0, 0)] {
            let mut blocked = unblocked_retries(
                100,
                initial_ticks,
                max_delay_ticks,
                u32::MAX,
                0,
                from_ref(&(100..101)),
            )?;
            assert_eq!(blocked.next(), None);
            assert_eq!(blocked.next(), None);
            assert_eq!(
                unblocked_retries(
                    100,
                    initial_ticks,
                    max_delay_ticks,
                    3,
                    0,
                    from_ref(&(0..100))
                )?
                .collect::<Vec<_>>(),
                [100; 3]
            );
        }
        Ok(())
    }

    #[test]
    fn maximum_timestamp_filters_retries_without_overflow() -> Result<(), InvalidRange> {
        assert_eq!(
            unblocked_retries(u64::MAX, 0, 0, u32::MAX, 0, from_ref(&(0..u64::MAX)))?
                .take(2)
                .collect::<Vec<_>>(),
            [u64::MAX; 2]
        );
        let mut near_limit = unblocked_retries(
            u64::MAX.saturating_sub(3),
            1,
            2,
            5,
            u64::MAX,
            from_ref(&(0..u64::MAX)),
        )?;
        assert_eq!(near_limit.next(), Some(u64::MAX));
        assert_eq!(near_limit.next(), None);
        assert_eq!(near_limit.next(), None);
        assert_eq!(
            unblocked_retries(u64::MAX, 1, 2, 5, u64::MAX, &[])?.next(),
            None
        );
        Ok(())
    }

    #[test]
    fn matches_reference_filter_for_every_small_range_pair() -> Result<(), InvalidRange> {
        let ranges: Vec<_> = (0..=9)
            .flat_map(|start| (start..=9).map(move |end| start..end))
            .collect();
        for first in &ranges {
            for second in &ranges {
                let blocked = [first.clone(), second.clone()];
                let expected: Vec<_> = [2, 4, 6, 8]
                    .into_iter()
                    .filter(|timestamp| !blocked.iter().any(|range| range.contains(timestamp)))
                    .collect();
                assert_eq!(
                    unblocked_retries(1, 1, 2, 4, 7, &blocked)?.collect::<Vec<_>>(),
                    expected
                );
            }
        }
        Ok(())
    }
}
