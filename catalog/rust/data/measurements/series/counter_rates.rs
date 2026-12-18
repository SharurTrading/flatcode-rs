//! Reset-aware rates per second.

use crate::counter_deltas::counter_deltas;
/// Takes timestamps in milliseconds and returns the end time, whole units per
/// second and reset flag for each interval. Invalid times return none.
#[must_use]
pub fn counter_rates(samples: &[(u64, u64)]) -> Option<Vec<(u64, u128, bool)>> {
    counter_deltas(samples)?
        .into_iter()
        .map(|delta| {
            let ms = delta.to_tick.checked_sub(delta.from_tick)?;
            let rate = u128::from(delta.increase)
                .checked_mul(1000)?
                .checked_div(u128::from(ms))?;
            Some((delta.to_tick, rate, delta.reset))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn computes_per_second_rates_and_recognizes_reset() {
        assert_eq!(
            counter_rates(&[(0, 1), (500, 4), (2000, 2)]),
            Some(vec![(500, 6, false), (2000, 1, true)])
        );
    }

    #[test]
    fn rejects_out_of_order_timestamps() {
        assert_eq!(counter_rates(&[(2, 1), (1, 2)]), None);
    }

    #[test]
    fn computes_maximum_counter_rate_without_overflow() {
        assert_eq!(
            counter_rates(&[(0, 0), (1, u64::MAX)]),
            Some(vec![(1, 18_446_744_073_709_551_615_000, false)])
        );
    }
}
