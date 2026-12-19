//! Checked offset and limit.

use std::{fmt, ops::Range};
/// A validated half-open request, independent of the final row count.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OffsetWindow(Range<usize>);
impl OffsetWindow {
    /// Returns a range safe to slice a collection of this length.
    #[must_use]
    pub fn within(&self, total: usize) -> Range<usize> {
        self.0.start.min(total)..self.0.end.min(total)
    }
}
/// The exclusive end cannot be represented.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OffsetOverflow;
impl fmt::Display for OffsetOverflow {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("offset plus limit exceeds usize")
    }
}
impl std::error::Error for OffsetOverflow {}
/// Validate pagination bounds before reading any rows.
/// Zero limit is valid. Clip both endpoints to the supplied total.
///
/// # Errors
/// Returns `OffsetOverflow` if the exclusive end exceeds `usize::MAX`.
pub fn offset_window(offset: usize, limit: usize) -> Result<OffsetWindow, OffsetOverflow> {
    let end = offset.checked_add(limit).ok_or(OffsetOverflow)?;
    Ok(OffsetWindow(offset..end))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clips_partial_and_past_end_windows_without_losing_the_requested_start() {
        let window = offset_window(2, 5).unwrap();
        assert_eq!(window.within(4), 2..4);
        assert_eq!(window.within(1), 1..1);
        assert_eq!(window.within(10), 2..7);
    }

    #[test]
    fn accepts_zero_width_at_the_maximum_but_rejects_one_more() {
        assert_eq!(offset_window(usize::MAX, 0).unwrap().within(5), 5..5);
        assert_eq!(offset_window(usize::MAX, 1), Err(OffsetOverflow));
    }
}
