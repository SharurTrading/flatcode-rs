//! Reset-aware counter deltas.

/// A pair of cumulative readings converted to an interval.
#[derive(Debug, PartialEq, Eq)]
pub struct CounterDelta {
    /// Exclusive starting timestamp.
    pub from_tick: u64,
    /// Inclusive ending timestamp.
    pub to_tick: u64,
    /// Observed increase, counting from zero after a reset.
    pub increase: u64,
    /// Whether the new reading was lower than the old reading.
    pub reset: bool,
}
/// Returns none if the timestamps are not strictly increasing.
#[must_use]
pub fn counter_deltas(samples: &[(u64, u64)]) -> Option<Vec<CounterDelta>> {
    samples
        .windows(2)
        .map(|pair| {
            let [(from_tick, before), (to_tick, after)] = *pair else {
                return None;
            };
            (from_tick < to_tick).then_some(CounterDelta {
                from_tick,
                to_tick,
                increase: after.checked_sub(before).unwrap_or(after),
                reset: after < before,
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn computes_increases_and_uses_new_value_after_reset() {
        let deltas =
            counter_deltas(&[(0, 4), (10, 7), (12, 2)]).expect("timestamps increase strictly");
        assert_eq!(deltas[0].increase, 3);
        assert!(!deltas[0].reset);
        assert!(deltas[1].reset);
        assert_eq!(deltas[1].increase, 2);
    }

    #[test]
    fn rejects_duplicate_timestamps_and_accepts_empty_input() {
        assert_eq!(counter_deltas(&[(2, 1), (2, 2)]), None);
        assert_eq!(counter_deltas(&[]), Some(vec![]));
    }
}
