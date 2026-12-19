//! Aggregate reset-aware cumulative counter increments by their observed endpoint period.
//!
//! ```rust
//! use app_components::period_counter_totals::counter_periods;
//! let origin_tick = 13;
//! let width_ticks = std::num::NonZeroU64::new(5).ok_or("width must be positive")?;
//! let samples = [(12, 7), (13, 10), (14, 11), (23, 2), (27, 4)];
//! assert_eq!((23 - origin_tick) / width_ticks.get(), 2);
//! assert_eq!(counter_periods(&samples, origin_tick, width_ticks), Ok(vec![
//!     app_components::period_counter_totals::CounterPeriod {
//!         period_index: 0, total_increase: 4, reset_count: 0,
//!     },
//!     app_components::period_counter_totals::CounterPeriod {
//!         period_index: 2, total_increase: 4, reset_count: 1,
//!     },
//! ]));
//! Ok::<(), &str>(())
//! ```

use crate::counter_deltas::counter_deltas;
use crate::time_buckets::time_buckets;
use std::{collections::BTreeMap, num::NonZeroU64};
/// Invalid source or period.
#[derive(Debug, PartialEq, Eq)]
pub enum PeriodCounterError {
    /// Counter timestamps fail strict ordering.
    Order,
    /// An endpoint precedes the origin.
    Origin,
    /// Aggregate overflow.
    Overflow,
}
/// One occupied period's observed counter increments and resets.
#[derive(Debug, PartialEq, Eq)]
pub struct CounterPeriod {
    /// Zero-based index relative to the supplied origin and width.
    pub period_index: u64,
    /// Sum of observed counter increments in counter units, widened to `u128`.
    pub total_increase: u128,
    /// Number of observed decreases (resets) in this period.
    pub reset_count: usize,
}

/// Returns a map keyed by ascending period start ticks, with values `(total_increase, reset_count)`.
///
/// `samples` are `(timestamp, cumulative_counter)` pairs in strictly increasing timestamp order.
/// Origin, width and timestamps use the same tick unit. The first sample is a baseline and may
/// precede the origin. A decrease counts as a reset to zero, so its increment is the new reading.
/// Assign each consecutive pair's entire increment and reset flag to the half-open period
/// containing its ending timestamp. Periods without interval endpoints are omitted, even when
/// crossed by a counter interval. A period with an observed zero increment is retained.
/// Unobserved resets and increment timing within an interval cannot be inferred.
/// The zero-based period index for a key is `(start_tick - origin) / width.get()`.
/// For `n` samples and `b` occupied periods, time is O(n log(b + 1)) and space is O(n + b).
///
/// # Errors
/// Rejects non-increasing timestamps (`Order`), interval endpoints before the origin (`Origin`),
/// and aggregate overflow (`Overflow`). The errors carry no source index. For row-level
/// diagnostics, the caller can check timestamp ordering and pre-origin endpoints independently.
pub fn period_counter_totals(
    samples: &[(u64, u64)],
    origin: u64,
    width: NonZeroU64,
) -> Result<BTreeMap<u64, (u128, usize)>, PeriodCounterError> {
    let deltas = counter_deltas(samples).ok_or(PeriodCounterError::Order)?;
    let endpoints: Vec<_> = deltas
        .into_iter()
        .map(|delta| (delta.to_tick, delta))
        .collect();
    let buckets = time_buckets(&endpoints, origin, width).ok_or(PeriodCounterError::Origin)?;
    buckets
        .into_iter()
        .map(|(tick, values)| {
            let total = values.iter().try_fold(0_u128, |sum, delta| {
                sum.checked_add(u128::from(delta.increase))
                    .ok_or(PeriodCounterError::Overflow)
            })?;
            let resets = values.iter().filter(|delta| delta.reset).count();
            Ok((tick, (total, resets)))
        })
        .collect()
}

/// Returns reset-aware totals in ascending, zero-based period index order.
/// Uses the same baseline, endpoint assignment and sparse-period semantics as
/// [`period_counter_totals`]. Converting the start ticks adds O(b) time and space for `b` periods.
///
/// # Errors
/// Returns the same errors as [`period_counter_totals`]. For row-level diagnostics, check strict
/// timestamp order and confirm every sample after the baseline is at or after the origin.
pub fn counter_periods(
    samples: &[(u64, u64)],
    origin: u64,
    width: NonZeroU64,
) -> Result<Vec<CounterPeriod>, PeriodCounterError> {
    period_counter_totals(samples, origin, width)?
        .into_iter()
        .map(|(start_tick, (total_increase, reset_count))| {
            let offset = start_tick
                .checked_sub(origin)
                .ok_or(PeriodCounterError::Origin)?;
            Ok(CounterPeriod {
                period_index: offset / width,
                total_increase,
                reset_count,
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn assigns_increments_and_reset_to_endpoint_period() {
        assert_eq!(
            period_counter_totals(
                &[(0, 3), (2, 5), (4, 1), (5, 2)],
                0,
                NonZeroU64::new(4).expect("positive width")
            ),
            Ok(BTreeMap::from([(0, (2, 0)), (4, (2, 1))]))
        );
    }

    #[test]
    fn initial_counter_is_not_an_increment() {
        assert_eq!(
            period_counter_totals(&[(0, 9)], 0, NonZeroU64::MIN),
            Ok(BTreeMap::new())
        );
    }

    #[test]
    fn rejects_invalid_order_and_pre_origin_endpoint() {
        assert_eq!(
            period_counter_totals(&[(1, 1), (1, 2)], 0, NonZeroU64::MIN),
            Err(PeriodCounterError::Order)
        );
        assert_eq!(
            period_counter_totals(&[(0, 1), (1, 2)], 2, NonZeroU64::MIN),
            Err(PeriodCounterError::Origin)
        );
    }

    #[test]
    fn reports_sparse_indices_and_resets_from_nonzero_origin() {
        let samples = [(12, 7), (13, 10), (14, 11), (23, 2), (27, 4), (28, 4)];
        let width = NonZeroU64::new(5).expect("positive width");
        assert_eq!(
            period_counter_totals(&samples, 13, width),
            Ok(BTreeMap::from([(13, (4, 0)), (23, (4, 1)), (28, (0, 0))]))
        );
        assert_eq!(
            counter_periods(&samples, 13, width),
            Ok(vec![
                CounterPeriod {
                    period_index: 0,
                    total_increase: 4,
                    reset_count: 0,
                },
                CounterPeriod {
                    period_index: 2,
                    total_increase: 4,
                    reset_count: 1,
                },
                CounterPeriod {
                    period_index: 3,
                    total_increase: 0,
                    reset_count: 0,
                },
            ])
        );
    }

    #[test]
    fn indexed_totals_require_an_interval() {
        assert_eq!(counter_periods(&[], 13, NonZeroU64::MIN), Ok(vec![]));
        assert_eq!(counter_periods(&[(12, 7)], 13, NonZeroU64::MIN), Ok(vec![]));
    }

    #[test]
    fn indexed_totals_preserve_input_errors() {
        assert_eq!(
            counter_periods(&[(14, 1), (14, 2)], 13, NonZeroU64::MIN),
            Err(PeriodCounterError::Order)
        );
        assert_eq!(
            counter_periods(&[(14, 1), (13, 2)], 13, NonZeroU64::MIN),
            Err(PeriodCounterError::Order)
        );
        assert_eq!(
            counter_periods(&[(11, 1), (12, 2)], 13, NonZeroU64::MIN),
            Err(PeriodCounterError::Origin)
        );
    }

    #[test]
    fn handles_maximum_tick_and_period_index() {
        assert_eq!(
            counter_periods(&[(0, 1), (u64::MAX, 2)], 0, NonZeroU64::MIN),
            Ok(vec![CounterPeriod {
                period_index: u64::MAX,
                total_increase: 1,
                reset_count: 0,
            }])
        );
    }

    #[test]
    fn widens_totals_after_a_reset_in_a_maximum_width_period() {
        let samples = [(11, 0), (12, u64::MAX), (13, 0), (u64::MAX, u64::MAX)];
        let total = u128::from(u64::MAX).checked_mul(2).expect("widened total");
        assert_eq!(
            counter_periods(&samples, 11, NonZeroU64::MAX),
            Ok(vec![CounterPeriod {
                period_index: 0,
                total_increase: total,
                reset_count: 1,
            }])
        );
    }

    #[test]
    fn indexed_totals_match_independent_period_scan() {
        let samples = [(10, 5_u64), (11, 5), (12, 9), (17, 1), (24, 6), (25, 2)];
        for origin in 8_u64..=11 {
            for width in [2_u8, 3, 5] {
                let width_ticks = u64::from(width);
                let mut expected = Vec::new();
                for (index, start) in (origin..=25).step_by(usize::from(width)).enumerate() {
                    let end = start.saturating_add(width_ticks);
                    let intervals: Vec<_> = samples
                        .windows(2)
                        .filter(|pair| (start..end).contains(&pair[1].0))
                        .collect();
                    if !intervals.is_empty() {
                        let increases = intervals.iter().map(|pair| {
                            let before = pair[0].1;
                            let after = pair[1].1;
                            u128::from(if after < before {
                                after
                            } else {
                                after.saturating_sub(before)
                            })
                        });
                        expected.push(CounterPeriod {
                            period_index: u64::try_from(index).expect("small fixture index"),
                            total_increase: increases.sum(),
                            reset_count: intervals.iter().filter(|p| p[1].1 < p[0].1).count(),
                        });
                    }
                }
                assert_eq!(
                    counter_periods(
                        &samples,
                        origin,
                        NonZeroU64::new(width_ticks).expect("positive width")
                    ),
                    Ok(expected)
                );
            }
        }
    }
}
