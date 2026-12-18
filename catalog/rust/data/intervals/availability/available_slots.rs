//! Minimum-duration selection of maximal available intervals.

use std::{num::NonZeroU64, ops::Range};

use crate::{availability::availability, merge_ranges::InvalidRange};

/// Returns maximal free gaps in `bounds` that can fit `duration` ticks.
///
/// Gaps retain their entire extent and are ordered by start. Empty intervals
/// contribute nothing. A gap exactly as long as the duration qualifies.
/// Empty bounds yield no gaps. All `u64` endpoints are supported without
/// enumerating ticks or individual possible starting positions.
/// For example, if two and five ticks are free in separate gaps, a duration
/// of three retains the entire five-tick gap.
///
/// # Errors
/// Returns [`InvalidRange`] if the bounds or any original busy range starts
/// after its end, including a range outside the bounds.
pub fn available_slots(
    busy: &[Range<u64>],
    bounds: Range<u64>,
    duration: NonZeroU64,
) -> Result<Vec<Range<u64>>, InvalidRange> {
    let mut gaps = availability(busy, bounds)?;
    gaps.retain(|gap| gap.end.saturating_sub(gap.start) >= duration.get());
    Ok(gaps)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn contract() {
        let busy = [8..10, 3..5, 2..3, 10..12, 4..4, 18..20];
        let two = NonZeroU64::new(2).unwrap();
        let three = NonZeroU64::new(3).unwrap();
        assert_eq!(
            available_slots(&busy, 0..16, two),
            Ok(vec![0..2, 5..8, 12..16])
        );
        assert_eq!(available_slots(&busy, 1..15, three), Ok(vec![5..8, 12..15]));
        assert_eq!(available_slots(&busy, 5..7, three), Ok(Vec::new()));
        assert_eq!(available_slots(&busy, 5..5, two), Ok(Vec::new()));
        assert_eq!(available_slots(&[0..1, 1..8], 0..8, two), Ok(Vec::new()));
        assert_eq!(
            available_slots(&[], 1..3, two),
            Ok(vec![Range { start: 1, end: 3 }])
        );
        let reversed = Range { start: 20, end: 19 };
        assert_eq!(
            available_slots(&[0..1, reversed.clone()], 0..8, two),
            Err(InvalidRange)
        );
        assert_eq!(
            available_slots(&[0..1, reversed.clone()], 0..0, two),
            Err(InvalidRange)
        );
        assert_eq!(available_slots(&[], reversed, two), Err(InvalidRange));
        assert_eq!(
            available_slots(&[], 0..u64::MAX, NonZeroU64::MAX),
            Ok(vec![Range {
                start: 0,
                end: u64::MAX
            }])
        );
        assert_eq!(
            available_slots(&[0..1, 1..1], 0..u64::MAX, NonZeroU64::MAX),
            Ok(Vec::new())
        );
        assert_eq!(
            available_slots(&[0..1, 2..2], 0..u64::MAX, NonZeroU64::MIN),
            Ok(vec![Range {
                start: 1,
                end: u64::MAX
            }])
        );
    }
}
