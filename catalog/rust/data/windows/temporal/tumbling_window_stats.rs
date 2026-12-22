//! Aggregate `(timestamp, value)` observations into aligned tumbling windows.
//!
//! ```rust
//! use app_components::tumbling_window_stats::tumbling_window_stats;
//! use app_components::tumbling_window_stats::TumblingBucket;
//! use std::num::NonZeroU64;
//!
//! let width = NonZeroU64::MIN.saturating_add(9);
//! let events = [(5, 10_i128), (12, 4), (19, -2), (2, 100)];
//! let report = tumbling_window_stats(&events, width, Some(10));
//! assert!(matches!(
//!     report,
//!     Ok(summary)
//!         if summary.late_count == 2
//!             && summary.buckets
//!                 == [TumblingBucket { start: 10, count: 2, sum: 2, min: -2, max: 4 }]
//! ));
//! ```

use std::collections::BTreeMap;
use std::num::NonZeroU64;

/// Error returned when a bucket sum overflows `i128`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TumblingWindowError {
    /// Adding an observation value into its bucket sum overflowed `i128`.
    Overflow,
}

/// Summary statistics for one aligned `[start, start + width)` tumbling bucket.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TumblingBucket {
    /// Inclusive start timestamp aligned to a multiple of `width`.
    pub start: u64,
    /// Number of on-time observations in this bucket.
    pub count: usize,
    /// Checked signed sum of observation values in this bucket.
    pub sum: i128,
    /// Minimum value observed in this bucket.
    pub min: i128,
    /// Maximum value observed in this bucket.
    pub max: i128,
}

/// Aggregated tumbling buckets paired with the count of late events dropped.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TumblingWindowReport {
    /// Non-empty aligned buckets ordered by ascending `start`.
    pub buckets: Vec<TumblingBucket>,
    /// Number of events with `timestamp < watermark` (`0` when `watermark` is `None`).
    pub late_count: usize,
}

/// Groups `(timestamp, value)` events into aligned `[start, start + width)` buckets.
///
/// When `watermark` is `Some(tick)`, events with `timestamp < tick` are excluded
/// from bucket statistics and counted in `late_count`. Events may arrive out of order.
///
/// # Errors
/// Returns [`TumblingWindowError::Overflow`] if any bucket's signed `i128` sum overflows.
pub fn tumbling_window_stats(
    events: &[(u64, i128)],
    width: NonZeroU64,
    watermark: Option<u64>,
) -> Result<TumblingWindowReport, TumblingWindowError> {
    let span = width.get();
    let mut buckets: BTreeMap<u64, TumblingBucket> = BTreeMap::new();
    let mut late_count = 0_usize;

    for &(timestamp, value) in events {
        if watermark.is_some_and(|mark| timestamp < mark) {
            late_count = late_count.saturating_add(1);
            continue;
        }
        let start = timestamp
            .checked_div(span)
            .and_then(|index| index.checked_mul(span))
            .ok_or(TumblingWindowError::Overflow)?;
        if let Some(bucket) = buckets.get_mut(&start) {
            bucket.count = bucket.count.saturating_add(1);
            bucket.sum = bucket
                .sum
                .checked_add(value)
                .ok_or(TumblingWindowError::Overflow)?;
            bucket.min = bucket.min.min(value);
            bucket.max = bucket.max.max(value);
        } else {
            buckets.insert(
                start,
                TumblingBucket {
                    start,
                    count: 1,
                    sum: value,
                    min: value,
                    max: value,
                },
            );
        }
    }

    Ok(TumblingWindowReport {
        buckets: buckets.into_values().collect(),
        late_count,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aligns_half_open_boundaries_and_handles_out_of_order_events() {
        let width = NonZeroU64::new(10).expect("positive width");
        let events = [(10, 5_i128), (9, -3), (0, 7), (19, 1), (20, 4), (10, -2)];
        let report = tumbling_window_stats(&events, width, None).expect("no overflow");
        assert_eq!(report.late_count, 0);
        assert_eq!(
            report.buckets,
            [
                TumblingBucket {
                    start: 0,
                    count: 2,
                    sum: 4,
                    min: -3,
                    max: 7,
                },
                TumblingBucket {
                    start: 10,
                    count: 3,
                    sum: 4,
                    min: -2,
                    max: 5,
                },
                TumblingBucket {
                    start: 20,
                    count: 1,
                    sum: 4,
                    min: 4,
                    max: 4,
                },
            ]
        );
    }

    #[test]
    fn treats_watermark_boundary_as_on_time_and_counts_earlier_as_late() {
        let width = NonZeroU64::new(10).expect("positive width");
        let events = [(9, 1_i128), (10, 2), (11, 3)];
        let report = tumbling_window_stats(&events, width, Some(10)).expect("no overflow");
        assert_eq!(report.late_count, 1);
        assert_eq!(
            report.buckets,
            [TumblingBucket {
                start: 10,
                count: 2,
                sum: 5,
                min: 2,
                max: 3,
            }]
        );
    }

    #[test]
    fn handles_empty_input_max_timestamp_and_overflow() {
        let width = NonZeroU64::new(10).expect("positive width");
        let empty = tumbling_window_stats(&[], width, Some(50)).expect("empty succeeds");
        assert_eq!(empty.buckets, []);
        assert_eq!(empty.late_count, 0);

        let max_tick =
            tumbling_window_stats(&[(u64::MAX, -1)], NonZeroU64::MIN, None).expect("valid max");
        assert_eq!(max_tick.buckets[0].start, u64::MAX);

        assert_eq!(
            tumbling_window_stats(&[(0, i128::MAX), (1, 1)], width, None),
            Err(TumblingWindowError::Overflow)
        );
    }
}
