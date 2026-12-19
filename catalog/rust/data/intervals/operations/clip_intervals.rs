//! Clip intervals to a window.

use crate::merge_ranges::InvalidRange;
use std::ops::Range;
/// Intersect each half-open range with bounds independently and drop empty overlaps.
/// Preserve input order, duplicates and overlaps. Validate all ranges, including those outside the window.
///
/// # Errors
/// Rejects a reversed window or range.
pub fn clip_intervals(
    ranges: &[Range<u64>],
    bounds: Range<u64>,
) -> Result<Vec<Range<u64>>, InvalidRange> {
    if bounds.start > bounds.end || ranges.iter().any(|r| r.start > r.end) {
        return Err(InvalidRange);
    }
    Ok(ranges
        .iter()
        .map(|r| r.start.max(bounds.start)..r.end.min(bounds.end))
        .filter(|r| !r.is_empty())
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preserves_overlaps_and_duplicate_endpoints_but_discards_touching_ranges() {
        let rows = [5..11, 0..2, 0..7, 5..9, 3..3];
        assert_eq!(clip_intervals(&rows, 2..8).unwrap(), [5..8, 2..7, 5..8]);
        assert_eq!(
            clip_intervals(&rows, 3..3).unwrap(),
            Vec::<Range<u64>>::new()
        );
    }

    #[test]
    fn rejects_reversed_bounds_and_disjoint_invalid_inputs() {
        let end = 8;
        assert_eq!(clip_intervals(&[], 9..end), Err(InvalidRange));
        assert_eq!(clip_intervals(&[1..1, 10..end], 1..2), Err(InvalidRange));
    }
}
