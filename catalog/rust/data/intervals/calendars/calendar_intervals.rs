//! Validate and flatten busy calendars.

use std::{fmt, ops::Range};
/// Position of the first reversed interval.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReversedInterval {
    /// Outer input position.
    pub calendar_index: usize,
    /// Position within the calendar.
    pub interval_index: usize,
}
impl fmt::Display for ReversedInterval {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "reversed interval {} in calendar {}",
            self.interval_index, self.calendar_index
        )
    }
}
impl std::error::Error for ReversedInterval {}
/// Find the first reversed busy interval by calendar and interval index before clipping.
/// Indices are zero based. Preserve order, empty and repeated ranges.
///
/// # Errors
/// Returns the position of the first range with decreasing endpoints.
pub fn calendar_intervals(
    calendars: &[&[Range<u64>]],
) -> Result<Vec<Range<u64>>, ReversedInterval> {
    let mut busy = Vec::new();
    for (calendar_index, calendar) in calendars.iter().enumerate() {
        for (interval_index, interval) in calendar.iter().enumerate() {
            if interval.start > interval.end {
                return Err(ReversedInterval {
                    calendar_index,
                    interval_index,
                });
            }
            busy.push(interval.clone());
        }
    }
    Ok(busy)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preserves_input_order_and_empty_intervals() {
        let first = [9..12, 1..1];
        assert_eq!(
            calendar_intervals(&[&[], &first, &first]).unwrap(),
            [9..12, 1..1, 9..12, 1..1]
        );
    }

    #[test]
    fn reports_the_first_bad_position_before_any_sorting() {
        let end = 2;
        let bad = [0..1, 9..end, 4..end];
        assert_eq!(
            calendar_intervals(&[&[], &bad, &bad]),
            Err(ReversedInterval {
                calendar_index: 1,
                interval_index: 1
            })
        );
    }
}
