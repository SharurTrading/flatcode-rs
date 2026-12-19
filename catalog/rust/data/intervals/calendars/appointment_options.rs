//! Limited grid booking options.

use crate::{
    grid_slots::grid_slots,
    shared_slots::{CalendarError, shared_slots},
};
use std::{num::NonZeroU64, ops::Range};
/// Find up to a requested number of grid aligned openings shared by every calendar.
/// Duration and step are independent positive ticks. Validate all ranges even for zero results. Grid origin is zero.
///
/// # Errors
/// Returns the reversed window or first malformed calendar position.
pub fn appointment_options(
    calendars: &[&[Range<u64>]],
    bounds: Range<u64>,
    duration: NonZeroU64,
    step: NonZeroU64,
    limit: usize,
) -> Result<Vec<Range<u64>>, CalendarError> {
    let gaps = shared_slots(calendars, bounds, duration)?;
    let mut choices = Vec::new();
    for gap in gaps {
        if choices.len() == limit {
            break;
        }
        let slots = grid_slots(gap, duration, step).map_err(|_| CalendarError::ReversedWindow)?;
        choices.extend(slots.take(limit.saturating_sub(choices.len())));
    }
    Ok(choices)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resumes_the_same_grid_after_a_busy_gap_and_obeys_the_limit() {
        let busy = [5..8, 16..20];
        let duration = NonZeroU64::new(2).unwrap();
        let step = NonZeroU64::new(3).unwrap();
        assert_eq!(
            appointment_options(&[&busy], 1..30, duration, step, 3).unwrap(),
            [3..5, 9..11, 12..14]
        );
    }

    #[test]
    fn zero_requested_results_still_validate_all_calendars() {
        let end = 3;
        let bad = [2..3, 5..end];
        assert!(matches!(
            appointment_options(&[&bad], 1..2, NonZeroU64::MIN, NonZeroU64::MIN, 0),
            Err(CalendarError::ReversedBusy(_))
        ));
    }
}
