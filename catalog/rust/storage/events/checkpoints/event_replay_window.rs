//! Convert absolute next-event cursors to retained log page ranges.
use std::num::NonZeroUsize;
use std::ops::Range;

/// Returns local indexes for an available replay page. A cursor at the
/// exclusive head returns an empty page; a pruned or future cursor is invalid.
#[must_use]
pub fn event_replay_window(
    first_retained: u64,
    length: usize,
    next: u64,
    limit: NonZeroUsize,
) -> Option<Range<usize>> {
    first_retained.checked_add(u64::try_from(length).ok()?)?;
    let start = usize::try_from(next.checked_sub(first_retained)?).ok()?;
    if start > length {
        return None;
    }
    Some(start..start.saturating_add(limit.get()).min(length))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn translates_absolute_cursor_and_caps_page_length() {
        assert_eq!(
            event_replay_window(10, 5, 11, NonZeroUsize::new(2).expect("positive")),
            Some(1..3)
        );
        assert_eq!(
            event_replay_window(10, 5, 14, NonZeroUsize::MAX),
            Some(4..5)
        );
    }
    #[test]
    fn cursor_at_head_returns_empty_page() {
        assert_eq!(
            event_replay_window(10, 5, 15, NonZeroUsize::MIN),
            Some(5..5)
        );
        assert_eq!(
            event_replay_window(u64::MAX, 0, u64::MAX, NonZeroUsize::MIN),
            Some(0..0)
        );
    }
    #[test]
    fn rejects_pruned_future_and_overflowing_history() {
        assert_eq!(event_replay_window(10, 5, 9, NonZeroUsize::MIN), None);
        assert_eq!(event_replay_window(10, 5, 16, NonZeroUsize::MIN), None);
        assert_eq!(
            event_replay_window(u64::MAX, 1, u64::MAX, NonZeroUsize::MIN),
            None
        );
    }
}
