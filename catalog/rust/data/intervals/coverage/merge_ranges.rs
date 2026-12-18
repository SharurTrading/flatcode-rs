//! Union of half-open unsigned ranges.

use std::{error::Error, fmt, ops::Range};

/// At least one supplied range starts after its end.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct InvalidRange;

impl fmt::Display for InvalidRange {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("input contains a range whose start exceeds its end")
    }
}

impl Error for InvalidRange {}

/// Merges overlapping or touching half-open ranges.
///
/// Empty ranges contribute nothing. The result is sorted by start and
/// contains only nonempty ranges, each separated from the next by a gap.
/// Input order does not affect the result. All `u64` endpoints are supported,
/// and empty input returns an empty result.
///
/// # Errors
///
/// Returns [`InvalidRange`] if any range has a start greater than its end.
pub fn merge_ranges(ranges: &[Range<u64>]) -> Result<Vec<Range<u64>>, InvalidRange> {
    if ranges.iter().any(|range| range.start > range.end) {
        return Err(InvalidRange);
    }
    let sorted = {
        let mut nonempty: Vec<_> = ranges
            .iter()
            .filter(|range| !range.is_empty())
            .cloned()
            .collect();
        nonempty.sort_unstable_by_key(|range| range.start);
        nonempty
    };

    let mut merged = Vec::<Range<u64>>::new();
    for range in sorted {
        if let Some(last) = merged.last_mut()
            && range.start <= last.end
        {
            last.end = last.end.max(range.end);
        } else {
            merged.push(range);
        }
    }
    Ok(merged)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn merges_overlapping_and_adjacent_ranges_and_discards_empty_ranges() {
        let ranges = [5..7, 1..3, 2..5, 1..3, 3..4, 9..11, 8..8, 4..5];
        assert_eq!(merge_ranges(&ranges), Ok(vec![1..7, 9..11]));
        assert_eq!(
            merge_ranges(&[6..8, 0..2, 2..6, 3..4]),
            Ok(vec![Range { start: 0, end: 8 }])
        );
        assert_eq!(merge_ranges(&[0..1, 2..3, 5..5]), Ok(vec![0..1, 2..3]));
    }

    #[test]
    fn merges_ranges_at_maximum_tick_without_overflow() {
        let near_max = u64::MAX.saturating_sub(1);
        assert_eq!(
            merge_ranges(&[near_max..u64::MAX, 0..near_max]),
            Ok(vec![Range {
                start: 0,
                end: u64::MAX
            }])
        );
    }

    #[test]
    fn empty_input_or_ranges_produce_no_merged_ranges() {
        assert_eq!(merge_ranges(&[0..0, u64::MAX..u64::MAX]), Ok(Vec::new()));
        assert_eq!(merge_ranges(&[]), Ok(Vec::new()));
    }

    #[test]
    fn rejects_reversed_ranges() {
        let reversed = Range { start: 4, end: 2 };
        assert_eq!(merge_ranges(&[0..5, reversed]), Err(InvalidRange));
    }
}
