//! Inclusive elapsed-time windows for caller-supplied timestamps.

/// Returns whether `now_tick` falls inside the inclusive window.
///
/// Use the same clock and unit for all inputs. A zero duration includes only the
/// start. A window extending past the timestamp range never wraps to zero.
/// For example, a window starting at 90 with duration 10 includes 100 but not 101.
#[must_use]
pub fn within_window(start_tick: u64, now_tick: u64, duration_ticks: u64) -> bool {
    start_tick <= now_tick && now_tick <= start_tick.saturating_add(duration_ticks)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_wide_integer_reference_at_inclusive_window_boundaries() {
        for start in [0, 1, 90, u64::MAX - 1, u64::MAX] {
            for duration in [0, 1, 10, u64::MAX] {
                let end = u128::from(start) + u128::from(duration);
                for now in [0, 1, 89, 90, 91, 99, 100, 101, u64::MAX - 1, u64::MAX] {
                    assert_eq!(
                        within_window(start, now, duration),
                        (u128::from(start)..=end).contains(&u128::from(now))
                    );
                }
            }
        }
    }
}
