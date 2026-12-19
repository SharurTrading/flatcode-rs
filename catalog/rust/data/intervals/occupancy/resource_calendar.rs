//! Availability by resource count.

use crate::{
    capacity_windows::capacity_windows,
    merge_ranges::{InvalidRange, merge_ranges},
};
use std::{num::NonZeroUsize, ops::Range};
/// Locate periods when at least a minimum number of calendars are simultaneously free.
/// Union each calendar before counting busy resources. The set of available resources may change inside a period.
///
/// # Errors
/// Rejects reversed bounds or intervals, including requests that cannot fit.
pub fn resource_calendar(
    calendars: &[&[Range<u64>]],
    bounds: Range<u64>,
    required: NonZeroUsize,
) -> Result<Vec<Range<u64>>, InvalidRange> {
    if bounds.start > bounds.end {
        return Err(InvalidRange);
    }
    let mut blocks = Vec::new();
    for calendar in calendars {
        blocks.extend(merge_ranges(calendar)?);
    }
    let Some(capacity) = NonZeroUsize::new(
        calendars
            .len()
            .saturating_sub(required.get().saturating_sub(1)),
    ) else {
        return Ok(Vec::new());
    };
    capacity_windows(&blocks, bounds, capacity)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn duplicate_bookings_on_one_calendar_use_one_resource() {
        let desk = [1..5, 2..6];
        let printer = [4..8, 9..10];
        assert_eq!(
            resource_calendar(&[&desk, &printer], 0..10, NonZeroUsize::MIN).unwrap(),
            [0..4, 6..10]
        );
    }

    #[test]
    fn too_few_calendars_still_check_the_window() {
        let end = 2;
        assert_eq!(
            resource_calendar(&[], 0..end, NonZeroUsize::MIN),
            Ok(vec![])
        );
        assert_eq!(
            resource_calendar(&[], 3..end, NonZeroUsize::MIN),
            Err(InvalidRange)
        );
    }
}
