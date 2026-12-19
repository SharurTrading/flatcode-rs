//! Trailing observation ranges over ordered event timestamps.

use std::ops::Range;
/// Returns a half-open index range ending at each observation.
///
/// # Errors
/// Reports the position of the first decreasing timestamp.
pub fn trailing_time_ranges(ticks: &[u64], lookback: u64) -> Result<Vec<Range<usize>>, usize> {
    let mut ranges = Vec::new();
    let mut start = 0;
    let mut previous = None;
    for (position, &tick) in ticks.iter().enumerate() {
        if previous.is_some_and(|value| value > tick) {
            return Err(position);
        }
        let cutoff = tick.saturating_sub(lookback);
        while ticks.get(start).is_some_and(|value| *value < cutoff) {
            start = start.saturating_add(1);
        }
        ranges.push(start..position.saturating_add(1));
        previous = Some(tick);
    }
    Ok(ranges)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn includes_boundary_and_prior_tied_events() {
        assert_eq!(
            trailing_time_ranges(&[0, 3, 3, 4], 3),
            Ok(vec![0..1, 0..2, 0..3, 1..4])
        );
    }

    #[test]
    fn zero_lookback_keeps_only_current_tick() {
        assert_eq!(
            trailing_time_ranges(&[1, 2, 2], 0),
            Ok(vec![0..1, 1..2, 1..3])
        );
    }

    #[test]
    fn rejects_decreasing_ticks() {
        assert_eq!(trailing_time_ranges(&[3, 1], 5), Err(1));
    }
}
