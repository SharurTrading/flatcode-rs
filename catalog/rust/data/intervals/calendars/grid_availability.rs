//! All free gaps and a limited selection of grid-aligned alternatives.

use crate::{availability::availability, grid_slots::grid_slots, merge_ranges::InvalidRange};
use std::{num::NonZeroU64, ops::Range};

/// Remaining time and the first matching candidates in chronological order.
#[derive(Debug, PartialEq, Eq)]
pub struct GridAvailability {
    /// Maximal free intervals, including those too short for a candidate.
    pub gaps: Vec<Range<u64>>,
    /// Alternative slots that may overlap each other.
    pub slots: Vec<Range<u64>>,
}

/// Find free gaps and take up to `limit` slots across all gaps on a zero-based grid.
/// Duration and step are independent. A slot may end exactly at a gap boundary.
///
/// # Errors
/// Returns [`InvalidRange`] for any reversed range, even when the limit is zero.
pub fn grid_availability(
    busy: &[Range<u64>],
    bounds: Range<u64>,
    duration: NonZeroU64,
    step: NonZeroU64,
    limit: usize,
) -> Result<GridAvailability, InvalidRange> {
    let gaps = availability(busy, bounds)?;
    let mut slots = Vec::new();
    for gap in &gaps {
        if slots.len() == limit {
            break;
        }
        let candidates = grid_slots(gap.clone(), duration, step)?;
        slots.extend(candidates.take(limit.saturating_sub(slots.len())));
    }
    Ok(GridAvailability { gaps, slots })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_limit_spans_all_gaps_and_keeps_short_gaps_visible() {
        let busy = [14..15, 2..3, 8..9];
        let duration = NonZeroU64::new(3).unwrap();
        let step = NonZeroU64::new(2).unwrap();
        let options = grid_availability(&busy, 1..25, duration, step, 2).unwrap();
        assert_eq!(options.gaps, [1..2, 3..8, 9..14, 15..25]);
        assert_eq!(options.slots, [4..7, 10..13]);
    }

    #[test]
    fn the_limit_stops_overlapping_alternatives_on_a_large_timeline() {
        let duration = NonZeroU64::new(3).unwrap();
        let options = grid_availability(&[], 0..u64::MAX, duration, NonZeroU64::MIN, 2).unwrap();
        assert_eq!(options.slots, [0..3, 1..4]);
    }

    #[test]
    fn a_zero_limit_still_validates_and_returns_the_free_intervals() {
        let tick = NonZeroU64::MIN;
        let options = grid_availability(&[2..5, 3..4], 0..7, tick, tick, 0).unwrap();
        assert_eq!(options.gaps, [0..2, 5..7]);
        assert_eq!(options.slots, Vec::<Range<u64>>::new());
        let end = 5;
        assert_eq!(
            grid_availability(&[1..2, 8..end], 0..4, tick, tick, 0),
            Err(InvalidRange)
        );
    }
}
