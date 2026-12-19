//! Common working intervals.

use crate::merge_ranges::{InvalidRange, merge_ranges};
use std::ops::Range;
/// Intersect the unions of two unsorted sets of allowed ranges.
/// Half-open. Merge overlaps and touching ranges before finding maximal intersections.
///
/// # Errors
/// Rejects any reversed range in either input.
pub fn intersect_schedules(
    left: &[Range<u64>],
    right: &[Range<u64>],
) -> Result<Vec<Range<u64>>, InvalidRange> {
    let left = merge_ranges(left)?;
    let right = merge_ranges(right)?;
    let mut first = left.iter().peekable();
    let mut second = right.iter().peekable();
    let mut intersections = Vec::new();
    while let (Some(a), Some(b)) = (first.peek(), second.peek()) {
        let overlap = a.start.max(b.start)..a.end.min(b.end);
        if !overlap.is_empty() {
            intersections.push(overlap);
        }
        if a.end <= b.end {
            first.next();
        } else {
            second.next();
        }
    }
    Ok(intersections)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn merges_touching_inputs_before_intersecting() {
        let a = [8..12, 1..5, 5..8];
        let b = [2..3, 6..9, 12..14];
        assert_eq!(intersect_schedules(&a, &b).unwrap(), [2..3, 6..9]);
    }

    #[test]
    fn checks_both_sides_even_when_the_first_is_empty() {
        let end = 0;
        assert_eq!(intersect_schedules(&[], &[0..0, 1..end]), Err(InvalidRange));
    }
}
