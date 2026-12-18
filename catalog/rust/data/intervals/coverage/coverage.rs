//! Bounded coverage of possibly overlapping half-open ranges.

use std::ops::Range;

use crate::merge_ranges::{InvalidRange, merge_ranges};

/// Snapshot of the union and its length returned by [`coverage`].
#[derive(Debug, Eq, PartialEq)]
pub struct Coverage {
    /// Sorted, nonempty, disjoint union blocks, with touching blocks merged.
    pub blocks: Vec<Range<u64>>,
    /// Total number of covered ticks across the blocks.
    pub covered_ticks: u64,
}

/// Returns the union of `ranges` clipped to the half-open `bounds` and its length.
///
/// Empty ranges contribute nothing, and empty bounds give zero coverage.
/// Input order does not affect the result. All `u64` endpoints are supported.
/// For example, covering `1..5` and `4..8` within `3..6` gives `3..6`
/// with three covered ticks.
///
/// # Errors
/// Returns [`InvalidRange`] if the bounds or any original range starts after its
/// end, including a range outside the bounds.
pub fn coverage(ranges: &[Range<u64>], bounds: Range<u64>) -> Result<Coverage, InvalidRange> {
    if bounds.start > bounds.end {
        return Err(InvalidRange);
    }
    let blocks: Vec<_> = merge_ranges(ranges)?
        .into_iter()
        .map(|block| block.start.max(bounds.start)..block.end.min(bounds.end))
        .filter(|block| !block.is_empty())
        .collect();
    // The disjoint blocks fit inside bounds, so the total is exact even at u64::MAX.
    let covered_ticks = blocks
        .iter()
        .map(|block| block.end.saturating_sub(block.start))
        .fold(0_u64, u64::saturating_add);
    Ok(Coverage {
        blocks,
        covered_ticks,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn merges_intersecting_ranges_and_counts_covered_ticks_within_bounds() {
        let ranges = [8..12, 2..4, 0..2, 3..6, 2..4, 7..7, 15..20];
        assert_eq!(
            coverage(&ranges, 1..10),
            Ok(Coverage {
                blocks: vec![1..6, 8..10],
                covered_ticks: 7,
            })
        );
    }

    #[test]
    fn empty_and_disjoint_ranges_have_zero_coverage() {
        for (ranges, bounds) in [
            (&[][..], 0..7),
            (&[0..1, 9..12][..], 1..9),
            (&[0..9, 4..4][..], 5..5),
        ] {
            assert_eq!(
                coverage(ranges, bounds),
                Ok(Coverage {
                    blocks: Vec::new(),
                    covered_ticks: 0,
                })
            );
        }
    }

    #[test]
    fn rejects_reversed_ranges_even_for_empty_bounds() {
        let reversed = Range { start: 10, end: 9 };
        assert_eq!(coverage(&[], reversed.clone()), Err(InvalidRange));
        assert_eq!(coverage(&[0..1, reversed.clone()], 0..5), Err(InvalidRange));
        assert_eq!(coverage(&[0..1, reversed], 0..0), Err(InvalidRange));
    }

    #[test]
    fn covers_maximum_tick_range_without_overflow() {
        assert_eq!(
            coverage(&[0..1, 1..u64::MAX], 0..u64::MAX),
            Ok(Coverage {
                blocks: vec![Range {
                    start: 0,
                    end: u64::MAX
                }],
                covered_ticks: u64::MAX,
            })
        );
    }

    #[test]
    fn matches_tick_by_tick_coverage_for_every_small_bound() {
        let ranges = [8..12, 2..4, 0..2, 3..6, 2..4, 7..7, 15..20];
        for start in 0..=8 {
            for end in start..=8 {
                let bounds = start..end;
                let coverage = coverage(&ranges, bounds.clone()).expect("valid nonreversed ranges");
                let expected: Vec<_> = bounds
                    .filter(|tick| ranges.iter().any(|range| range.contains(tick)))
                    .collect();
                let covered: Vec<_> = coverage.blocks.iter().cloned().flatten().collect();
                assert_eq!(covered, expected);
                assert_eq!(
                    coverage.covered_ticks,
                    u64::try_from(expected.len()).expect("small fixture length fits in u64")
                );
                assert!(coverage.blocks.iter().all(|block| !block.is_empty()));
                assert!(
                    coverage
                        .blocks
                        .windows(2)
                        .all(|pair| pair[0].end < pair[1].start)
                );
            }
        }
    }
}
