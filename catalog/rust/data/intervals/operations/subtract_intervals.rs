//! Subtract blocked ranges.

use crate::{
    availability::availability,
    intersect_schedules::intersect_schedules,
    merge_ranges::{InvalidRange, merge_ranges},
};
use std::ops::Range;
/// Remove blocked spans from a set of allowed intervals and return maximal remaining gaps.
/// Half-open sets in arbitrary order. Touching fragments coalesce.
///
/// # Errors
/// Rejects reversed endpoints in either set.
pub fn subtract_intervals(
    allowed: &[Range<u64>],
    blocked: &[Range<u64>],
) -> Result<Vec<Range<u64>>, InvalidRange> {
    let allowed = merge_ranges(allowed)?;
    let end = allowed.last().map_or(0, |r| r.end);
    let open = availability(blocked, 0..end)?;
    intersect_schedules(&allowed, &open)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn removes_blackouts_spanning_multiple_disjoint_windows() {
        assert_eq!(
            subtract_intervals(&[9..14, 2..6, 5..7], &[4..10, 11..12]).unwrap(),
            [2..4, 10..11, 12..14]
        );
    }

    #[test]
    fn empty_allowed_time_still_checks_blackouts() {
        let end = 0;
        assert_eq!(subtract_intervals(&[], &[0..1, 2..end]), Err(InvalidRange));
    }
}
