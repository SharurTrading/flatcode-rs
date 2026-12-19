//! Grid aligned booking slots.

use crate::merge_ranges::InvalidRange;
use std::{num::NonZeroU64, ops::Range};
/// Schedule fixed length slots on a regular grid inside a free interval.
/// Grid starts at zero. Adjacent candidates may overlap. Produce lazily, stopping before overflow.
///
/// # Errors
/// Rejects a reversed interval.
pub fn grid_slots(
    gap: Range<u64>,
    duration: NonZeroU64,
    step: NonZeroU64,
) -> Result<impl Iterator<Item = Range<u64>>, InvalidRange> {
    if gap.start > gap.end {
        return Err(InvalidRange);
    }
    let first = gap.start.checked_next_multiple_of(step.get());
    let starts = std::iter::successors(first, move |n| n.checked_add(step.get()));
    Ok(starts.map_while(move |start| {
        let end = start.checked_add(duration.get())?;
        (end <= gap.end).then_some(start..end)
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn aligns_up_and_keeps_a_slot_ending_exactly_at_the_limit() {
        let step = NonZeroU64::new(5).unwrap();
        let length = NonZeroU64::new(7).unwrap();
        assert_eq!(
            grid_slots(1..17, length, step).unwrap().collect::<Vec<_>>(),
            [5..12, 10..17]
        );
    }

    #[test]
    fn rounding_and_duration_overflow_never_wrap() {
        let end = u64::MAX;
        assert_eq!(
            grid_slots(end..end, NonZeroU64::MIN, NonZeroU64::new(2).unwrap())
                .unwrap()
                .next(),
            None
        );
        let start = 1;
        assert!(grid_slots(end..start, NonZeroU64::MIN, NonZeroU64::MIN).is_err());
    }
}
