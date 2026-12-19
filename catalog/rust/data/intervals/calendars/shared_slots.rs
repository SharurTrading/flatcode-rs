//! Shared calendar gaps by minimum duration.
//!
//! ```rust
//! use app_components::shared_slots::shared_slots;
//! // Use span(a, b) in tests. Clippy rejects [a..b], vec![a..b] and literal reversed ranges.
//! let span = |start, end| start..end;
//! let room = [span(3, 6)];
//! let staff = [span(1, 2)];
//! let free = shared_slots(&[&room, &staff], 0..6, std::num::NonZeroU64::MIN);
//! assert_eq!(free, Ok(vec![span(0, 1), span(2, 3)]));
//! let bad = [span(6, 3)];
//! let invalid = shared_slots(&[&room, &bad], 0..6, std::num::NonZeroU64::MIN);
//! assert!(matches!(invalid, Err(app_components::shared_slots::CalendarError::ReversedBusy(at))
//!     if at.calendar_index == 1 && at.interval_index == 0));
//! ```

pub use crate::calendar_intervals::ReversedInterval;
use crate::{available_slots::available_slots, calendar_intervals::calendar_intervals};
use std::{fmt, num::NonZeroU64, ops::Range};
/// Invalid input to a shared schedule.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CalendarError {
    /// The window ends before it starts.
    ReversedWindow,
    /// An original busy range ends before it starts.
    ReversedBusy(ReversedInterval),
}
impl fmt::Display for CalendarError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ReversedWindow => f.write_str("reversed working window"),
            Self::ReversedBusy(position) => position.fmt(f),
        }
    }
}
impl std::error::Error for CalendarError {}
/// Find maximal free intervals across busy calendars and report indexed input errors.
/// Half-open bounds. Validate window first, then every range. Return entire gaps in start order.
///
/// # Errors
/// Returns `CalendarError` on reversed endpoints even outside the window.
pub fn shared_slots(
    calendars: &[&[Range<u64>]],
    window: Range<u64>,
    duration: NonZeroU64,
) -> Result<Vec<Range<u64>>, CalendarError> {
    if window.start > window.end {
        return Err(CalendarError::ReversedWindow);
    }
    let busy = calendar_intervals(calendars).map_err(CalendarError::ReversedBusy)?;
    available_slots(&busy, window, duration).map_err(|_| CalendarError::ReversedWindow)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn applies_minimum_duration_to_whole_gaps_after_combining_calendars() {
        let staff = [8..10, 0..2, 4..5];
        let rooms = [5..6, 9..12];
        let duration = NonZeroU64::new(3).unwrap();
        assert_eq!(
            shared_slots(&[&staff, &rooms], 1..16, duration).unwrap(),
            std::iter::once(12..16).collect::<Vec<_>>()
        );
        assert_eq!(
            shared_slots(&[], 1..4, duration).unwrap(),
            std::iter::once(1..4).collect::<Vec<_>>()
        );
    }

    #[test]
    fn checks_window_before_calendars_even_when_no_booking_could_fit() {
        let end = 1;
        let bad = [2..2, 12..end];
        assert_eq!(
            shared_slots(&[&bad], 2..end, NonZeroU64::MIN),
            Err(CalendarError::ReversedWindow)
        );
        assert_eq!(
            shared_slots(&[&[], &bad], 0..0, NonZeroU64::MIN),
            Err(CalendarError::ReversedBusy(ReversedInterval {
                calendar_index: 1,
                interval_index: 1
            }))
        );
    }
}
