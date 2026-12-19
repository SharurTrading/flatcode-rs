//! Peak concurrency periods.

use crate::{merge_ranges::InvalidRange, occupancy_profile::occupancy_profile};
use std::ops::Range;
/// Find the maximum number of overlapping bookings and every interval attaining it.
/// Return zero and no periods for idle or empty bounds.
///
/// # Errors
/// Rejects reversed bookings or bounds.
pub fn peak_occupancy(
    bookings: &[Range<u64>],
    bounds: Range<u64>,
) -> Result<(usize, Vec<Range<u64>>), InvalidRange> {
    let levels = occupancy_profile(bookings, bounds)?;
    let peak = levels.iter().map(|s| s.active).max().unwrap_or(0);
    let periods = levels
        .into_iter()
        .filter(|s| peak > 0 && s.active == peak)
        .map(|s| s.span)
        .collect();
    Ok((peak, periods))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn returns_every_period_tied_for_the_peak() {
        assert_eq!(
            peak_occupancy(&[0..10, 2..6, 8..12], 0..9),
            Ok((2, vec![2..6, 8..9]))
        );
    }

    #[test]
    fn distinguishes_an_idle_window_from_a_reversed_window() {
        let end = 2;
        assert_eq!(peak_occupancy(&[], 1..end), Ok((0, vec![])));
        assert_eq!(peak_occupancy(&[], 3..end), Err(InvalidRange));
    }
}
