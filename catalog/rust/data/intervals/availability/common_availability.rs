//! Maximal gaps available across any number of busy-range collections.

use std::ops::Range;

use crate::{availability::availability, merge_ranges::InvalidRange};

/// Returns the maximal gaps in `bounds` that are free in every calendar.
///
/// Each calendar supplies half-open busy ranges, in any order. The gaps are
/// nonempty and sorted by start. No calendars, or only empty calendars, leave
/// the entire nonempty bounds free. Empty bounds yield no gaps. All `u64`
/// endpoints are supported. For example, calendars busy at `1..3` and `2..4`
/// leave the common gaps `0..1` and `4..5` within `0..5`.
///
/// # Errors
/// Returns [`InvalidRange`] if the bounds or any original calendar range starts
/// after its end, including a range outside the bounds.
pub fn common_availability(
    calendars: &[&[Range<u64>]],
    bounds: Range<u64>,
) -> Result<Vec<Range<u64>>, InvalidRange> {
    let busy: Vec<_> = calendars
        .iter()
        .flat_map(|calendar| calendar.iter().cloned())
        .collect();
    availability(&busy, bounds)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_shared_free_gaps_independent_of_calendar_order() {
        let first = [8..10, 1..3, 2..4, 11..11];
        let second = [4..6, 3..5, 0..1, 12..15];
        let third = [10..11, 5..7, 8..9];
        let calendars: &[&[Range<u64>]] = &[&first, &[], &second, &third];
        assert_eq!(
            common_availability(calendars, 2..16),
            Ok(vec![7..8, 11..12, 15..16])
        );
        assert_eq!(
            common_availability(&[&third, &second, &first], 2..13),
            Ok(vec![7..8, 11..12])
        );
    }

    #[test]
    fn handles_empty_calendars_bounds_and_full_coverage() {
        let first = [8..10, 1..3, 2..4, 11..11];
        let second = [4..6, 3..5, 0..1, 12..15];
        let third = [10..11, 5..7, 8..9];
        let calendars: &[&[Range<u64>]] = &[&first, &[], &second, &third];
        assert_eq!(
            common_availability(&[], 1..9),
            Ok(vec![Range { start: 1, end: 9 }])
        );
        assert_eq!(
            common_availability(&[&[], &[]], 0..u64::MAX),
            Ok(vec![Range {
                start: 0,
                end: u64::MAX
            }])
        );
        assert_eq!(common_availability(calendars, 4..4), Ok(Vec::new()));
        assert_eq!(
            common_availability(
                &[&[0..1, 1..1], &[1..u64::MAX, u64::MAX..u64::MAX]],
                0..u64::MAX
            ),
            Ok(Vec::new())
        );
    }

    #[test]
    fn rejects_reversed_ranges_even_for_empty_bounds() {
        let first = [8..10, 1..3, 2..4, 11..11];
        let reversed = Range { start: 20, end: 19 };
        assert_eq!(
            common_availability(&[&first, &[0..1, reversed.clone()]], 0..8),
            Err(InvalidRange)
        );
        assert_eq!(
            common_availability(&[&first, &[0..1, reversed.clone()]], 0..0),
            Err(InvalidRange)
        );
        assert_eq!(common_availability(&[], reversed), Err(InvalidRange));
    }

    #[test]
    fn matches_tick_by_tick_shared_free_time_for_every_small_bound() {
        let first = [8..10, 1..3, 2..4, 11..11];
        let second = [4..6, 3..5, 0..1, 12..15];
        let third = [10..11, 5..7, 8..9];
        let calendars: &[&[Range<u64>]] = &[&first, &[], &second, &third];
        for start in 0..=16 {
            for end in start..=16 {
                let bounds = start..end;
                let gaps = common_availability(calendars, bounds.clone())
                    .expect("valid nonreversed ranges");
                let expected: Vec<_> = bounds
                    .filter(|tick| {
                        calendars
                            .iter()
                            .all(|calendar| calendar.iter().all(|range| !range.contains(tick)))
                    })
                    .collect();
                assert_eq!(gaps.iter().cloned().flatten().collect::<Vec<_>>(), expected);
                assert!(gaps.iter().all(|gap| !gap.is_empty()));
                assert!(gaps.windows(2).all(|pair| pair[0].end < pair[1].start));
            }
        }
    }
}
