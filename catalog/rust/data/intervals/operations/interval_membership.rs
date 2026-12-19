//! Batch point membership.

use crate::merge_ranges::{InvalidRange, merge_ranges};
use std::ops::Range;
/// Classify timestamps by membership in the union of unsorted intervals.
/// Membership includes starts and excludes ends. Return booleans in timestamp order.
///
/// # Errors
/// Rejects any reversed interval before evaluating timestamps.
pub fn interval_membership(
    intervals: &[Range<u64>],
    points: &[u64],
) -> Result<Vec<bool>, InvalidRange> {
    let spans = merge_ranges(intervals)?;
    Ok(points
        .iter()
        .map(|time| {
            let i = spans.partition_point(|r| r.end <= *time);
            spans.get(i).is_some_and(|r| r.contains(time))
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_a_direct_scan_at_open_ends_and_repeated_points() {
        let ranges = [8..10, 2..4, 3..7, 0..0];
        let points = [10, 4, 8, 0, 2, 7, 8, 9, 1, u64::MAX];
        assert_eq!(
            interval_membership(&ranges, &points).unwrap(),
            points.map(|p| ranges.iter().any(|r| r.contains(&p)))
        );
    }

    #[test]
    fn invalid_intervals_fail_even_without_probes() {
        let end = 3;
        assert_eq!(interval_membership(&[1..2, 5..end], &[]), Err(InvalidRange));
    }
}
