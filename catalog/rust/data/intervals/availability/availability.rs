//! Maximal unoccupied gaps within bounded half-open ranges.

use std::ops::Range;

use crate::{coverage::coverage, merge_ranges::InvalidRange};

/// Returns all maximal free gaps in `bounds` after excluding the union of `busy`.
///
/// Gaps are nonempty, disjoint, and ordered by start. Empty busy ranges
/// contribute nothing. If `busy` is empty, the result is the whole nonempty
/// bounds. Empty bounds yield no gaps. All `u64` endpoints are supported.
/// For example, busy ranges `2..4` and `4..6` in `0..8` leave `0..2` and `6..8`.
///
/// # Errors
/// Returns [`InvalidRange`] if the bounds or any original busy range starts
/// after its end, including a range outside the bounds.
pub fn availability(
    busy: &[Range<u64>],
    bounds: Range<u64>,
) -> Result<Vec<Range<u64>>, InvalidRange> {
    let mut start = bounds.start;
    let end = bounds.end;
    let covered = coverage(busy, bounds)?;
    let mut free = Vec::new();
    for block in covered.blocks {
        if start < block.start {
            free.push(start..block.start);
        }
        start = block.end;
    }
    if start < end {
        free.push(start..end);
    }
    Ok(free)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn returns_free_gaps_clipped_to_bounds() {
        let busy = [8..11, 1..3, 2..5, 5..6, 7..7, 12..15];
        assert_eq!(availability(&busy, 2..13), Ok(vec![6..8, 11..12]));
        assert_eq!(
            availability(&busy, 0..16),
            Ok(vec![0..1, 6..8, 11..12, 15..16])
        );
    }

    #[test]
    fn handles_empty_busy_all_busy_and_empty_bounds() {
        let busy = [8..11, 1..3, 2..5, 5..6, 7..7, 12..15];
        assert_eq!(
            availability(&[], 1..9),
            Ok(vec![Range { start: 1, end: 9 }])
        );
        assert_eq!(availability(&[0..2, 2..9], 1..9), Ok(Vec::new()));
        assert_eq!(availability(&busy, 4..4), Ok(Vec::new()));
    }

    #[test]
    fn rejects_reversed_ranges_even_for_empty_bounds() {
        let reversed = Range { start: 20, end: 19 };
        assert_eq!(
            availability(&[0..1, reversed.clone()], 0..8),
            Err(InvalidRange)
        );
        assert_eq!(
            availability(&[0..1, reversed.clone()], 0..0),
            Err(InvalidRange)
        );
        assert_eq!(availability(&[], reversed), Err(InvalidRange));
    }

    #[test]
    fn finds_gaps_at_maximum_tick_without_overflow() {
        assert_eq!(
            availability(&[1..2, 3..u64::MAX], 0..u64::MAX),
            Ok(vec![0..1, 2..3])
        );
        assert_eq!(
            availability(&[0..1, 1..1], 0..u64::MAX),
            Ok(vec![Range {
                start: 1,
                end: u64::MAX
            }])
        );
        assert_eq!(
            availability(&[], 0..u64::MAX),
            Ok(vec![Range {
                start: 0,
                end: u64::MAX
            }])
        );
    }

    #[test]
    fn matches_tick_by_tick_free_time_for_every_small_bound() {
        let busy = [8..11, 1..3, 2..5, 5..6, 7..7, 12..15];
        for start in 0..=16 {
            for end in start..=16 {
                let bounds = start..end;
                let gaps = availability(&busy, bounds.clone()).expect("valid nonreversed ranges");
                let expected: Vec<_> = bounds
                    .filter(|tick| !busy.iter().any(|range| range.contains(tick)))
                    .collect();
                assert_eq!(gaps.iter().cloned().flatten().collect::<Vec<_>>(), expected);
                assert!(gaps.iter().all(|gap| !gap.is_empty()));
                assert!(gaps.windows(2).all(|pair| pair[0].end < pair[1].start));
            }
        }
    }
}
