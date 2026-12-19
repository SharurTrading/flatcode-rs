//! Earliest shared booking.

use crate::shared_slots::{CalendarError, shared_slots};
use std::{num::NonZeroU64, ops::Range};
/// Find the first exact duration interval that all calendars can accept.
/// Use half-open intervals. Validate every busy range before returning a start including calendars after an apparent fit.
///
/// # Errors
/// Returns the reversed window or the first malformed calendar position.
pub fn earliest_booking(
    calendars: &[&[Range<u64>]],
    bounds: Range<u64>,
    duration: NonZeroU64,
) -> Result<Option<Range<u64>>, CalendarError> {
    let free = shared_slots(calendars, bounds, duration)?;
    Ok(free
        .first()
        .map(|gap| gap.start..gap.start.saturating_add(duration.get())))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn truncates_the_earliest_qualifying_gap_to_the_exact_duration() {
        let first = [2..4, 9..11];
        let second = [0..3, 5..7];
        let duration = NonZeroU64::new(2).unwrap();
        assert_eq!(
            earliest_booking(&[&first, &second], 0..20, duration),
            Ok(Some(7..9))
        );
        assert_eq!(
            earliest_booking(&[&first, &second], 0..8, duration),
            Ok(None)
        );
    }

    #[test]
    fn malformed_window_cannot_report_a_booking() {
        let end = 1;
        assert_eq!(
            earliest_booking(&[], 4..end, NonZeroU64::MIN),
            Err(CalendarError::ReversedWindow)
        );
    }
}
