//! Availability below a concurrency limit.

use crate::{
    merge_ranges::{InvalidRange, merge_ranges},
    occupancy_profile::occupancy_profile,
};
use std::{num::NonZeroUsize, ops::Range};
/// Return maximal free windows where another booking would fit below a capacity limit.
/// Each interval uses one unit. Merge adjacent periods even when the count changes. Half-open intervals.
///
/// # Errors
/// Rejects reversed intervals or bounds.
pub fn capacity_windows(
    busy: &[Range<u64>],
    bounds: Range<u64>,
    capacity: NonZeroUsize,
) -> Result<Vec<Range<u64>>, InvalidRange> {
    let available: Vec<_> = occupancy_profile(busy, bounds)?
        .into_iter()
        .filter(|s| s.active < capacity.get())
        .map(|s| s.span)
        .collect();
    merge_ranges(&available)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn returns_maximal_spans_across_allowed_changes_in_load() {
        let busy = [1..6, 3..5, 6..8];
        assert_eq!(
            capacity_windows(&busy, 0..9, NonZeroUsize::new(2).unwrap()).unwrap(),
            [0..3, 5..9]
        );
        assert_eq!(
            capacity_windows(&busy, 0..9, NonZeroUsize::MIN).unwrap(),
            [0..1, 8..9]
        );
    }

    #[test]
    fn invalid_window_is_rejected_even_without_bookings() {
        let end = 2;
        assert_eq!(
            capacity_windows(&[], 3..end, NonZeroUsize::MIN),
            Err(InvalidRange)
        );
    }
}
