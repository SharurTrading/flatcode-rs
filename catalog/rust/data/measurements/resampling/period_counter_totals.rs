//! Aggregate counter deltas by their observed endpoint period.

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
/// Returns widened increments and reset counts per nonempty period.
///
/// # Errors
/// Rejects invalid time order, endpoints before origin, and overflow.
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
}
