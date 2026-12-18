//! Filtering event pages while tracking the last scanned event.

use crate::event_history::{EventHistory, HistoryError, HistoryEvent};
use std::num::NonZeroUsize;

/// A filtered event page with its scanned-through cursor.
#[derive(Debug, Eq, PartialEq)]
pub struct FilteredEventPage<'a, T> {
    /// Events matching the supplied predicate.
    pub events: Vec<&'a HistoryEvent<T>>,
    /// Cursor after scanning, even if no event matched.
    pub cursor: u64,
}

/// Filters a bounded number of inspected history events and advances the
/// cursor through every inspected event.
///
/// # Errors
///
/// Propagates rejected history cursors before the filter is called.
pub fn filtered_event_page<T>(
    history: &EventHistory<T>,
    cursor: u64,
    scan_limit: NonZeroUsize,
    mut include: impl FnMut(&T) -> bool,
) -> Result<FilteredEventPage<'_, T>, HistoryError> {
    let inspected = history.after(cursor, scan_limit)?;
    let cursor = inspected.last().map_or(cursor, |event| event.position);
    let events = inspected
        .into_iter()
        .filter(|event| include(&event.event))
        .collect();
    Ok(FilteredEventPage { events, cursor })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cursor_advances_over_unmatched_events_and_rejects_future_cursor() {
        let size = NonZeroUsize::new(2).expect("positive page size");
        let mut history = EventHistory::new(size);
        history.append(1).expect("first event appended");
        history.append(2).expect("second event appended");
        let empty = filtered_event_page(&history, 0, NonZeroUsize::MIN, |&value| value == 2)
            .expect("filtered page available");
        assert_eq!(empty.events, [] as [&HistoryEvent<i32>; 0]);
        assert_eq!(empty.cursor, 1);
        let page = filtered_event_page(&history, empty.cursor, size, |&value| value == 2)
            .expect("filtered page available");
        assert_eq!(page.events[0].event, 2);
        assert_eq!(page.cursor, 2);
        assert_eq!(
            filtered_event_page(&history, 2, size, |_| true)
                .expect("page at endpoint available")
                .cursor,
            2
        );
        assert_eq!(
            filtered_event_page(&history, 3, size, |_| true),
            Err(HistoryError::Future)
        );
    }
}
