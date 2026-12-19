//! Coalesce nearby intervals.

use crate::merge_ranges::{InvalidRange, merge_ranges};
use std::ops::Range;
/// Merge ranges separated by no more than a caller supplied gap.
/// The resulting envelope includes the bridged idle time. Empty intervals are ignored.
///
/// # Errors
/// Rejects any reversed interval.
pub fn bridge_gaps(
    intervals: &[Range<u64>],
    tolerance: u64,
) -> Result<Vec<Range<u64>>, InvalidRange> {
    let mut result: Vec<Range<u64>> = Vec::new();
    for next in merge_ranges(intervals)? {
        if let Some(last) = result.last_mut()
            && next.start.saturating_sub(last.end) <= tolerance
        {
            last.end = next.end;
        } else {
            result.push(next);
        }
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chains_gaps_at_the_limit_and_keeps_larger_breaks() {
        assert_eq!(
            bridge_gaps(&[9..10, 0..1, 3..5, 7..7], 2).unwrap(),
            [0..5, 9..10]
        );
    }

    #[test]
    fn never_adds_the_tolerance_to_a_large_endpoint() {
        let ranges = [1..2, 8..u64::MAX];
        let merged = bridge_gaps(&ranges, u64::MAX).unwrap();
        assert_eq!(merged.len(), 1);
        assert_eq!(merged[0], 1..u64::MAX);
        let end = 0;
        assert_eq!(bridge_gaps(&[1..end, 2..3], 0), Err(InvalidRange));
    }
}
