//! Overlapping booking pairs.

use crate::merge_ranges::InvalidRange;
use std::ops::Range;
/// Identify all overlapping intervals by original row number.
/// Half-open. Return pairs in ascending input order. Touching and empty ranges never conflict.
///
/// # Errors
/// Rejects any reversed range.
pub fn conflict_pairs(ranges: &[Range<u64>]) -> Result<Vec<(usize, usize)>, InvalidRange> {
    let mut pairs = Vec::new();
    for (later, b) in ranges.iter().enumerate() {
        if b.start > b.end {
            return Err(InvalidRange);
        }
        for (earlier, a) in ranges[..later].iter().enumerate() {
            if a.start.max(b.start) < a.end.min(b.end) {
                pairs.push((earlier, later));
            }
        }
    }
    pairs.sort_unstable();
    Ok(pairs)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compares_half_open_intersections_in_input_order() {
        let rows = [5..8, 2..5, 4..6, 5..5, 6..7, 5..8];
        assert_eq!(
            conflict_pairs(&rows).unwrap(),
            [(0, 2), (0, 4), (0, 5), (1, 2), (2, 5), (4, 5)]
        );
    }

    #[test]
    fn invalid_tail_discards_all_pairs() {
        let end = 1;
        assert_eq!(conflict_pairs(&[1..3, 1..3, 4..end]), Err(InvalidRange));
    }
}
