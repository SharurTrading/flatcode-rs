//! Bounded replayable event history with explicit retention gaps.

use std::collections::VecDeque;
use std::num::NonZeroUsize;

/// Event with a contiguous position in a stream.
#[derive(Debug, Eq, PartialEq)]
pub struct HistoryEvent<T> {
    /// Stream position beginning at one.
    pub position: u64,
    /// Stored event.
    pub event: T,
}

/// Cursor rejected by a history page.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum HistoryError {
    /// The requested cursor predates retained events.
    Expired,
    /// The requested cursor has not been issued.
    Future,
}

/// Retains the most recent events within a fixed capacity.
#[derive(Debug)]
pub struct EventHistory<T> {
    capacity: NonZeroUsize,
    latest: u64,
    events: VecDeque<HistoryEvent<T>>,
}

impl<T> EventHistory<T> {
    /// Creates an empty history with the given event retention capacity.
    #[must_use]
    pub const fn new(capacity: NonZeroUsize) -> Self {
        Self {
            capacity,
            latest: 0,
            events: VecDeque::new(),
        }
    }

    /// Appends one event and returns its position.
    ///
    /// # Errors
    ///
    /// Returns the original event on sequence space exhaustion.
    pub fn append(&mut self, event: T) -> Result<u64, T> {
        let Some(position) = self.latest.checked_add(1) else {
            return Err(event);
        };
        if self.events.len() == self.capacity.get() {
            self.events.pop_front();
        }
        self.events.push_back(HistoryEvent { position, event });
        self.latest = position;
        Ok(position)
    }

    /// Reads up to `limit` retained events strictly after a cursor.
    ///
    /// # Errors
    ///
    /// Rejects future cursors and cursors that would silently skip evicted events.
    pub fn after(
        &self,
        cursor: u64,
        limit: NonZeroUsize,
    ) -> Result<Vec<&HistoryEvent<T>>, HistoryError> {
        if cursor > self.latest {
            return Err(HistoryError::Future);
        }
        if self
            .events
            .front()
            .is_some_and(|first| cursor.saturating_add(1) < first.position)
        {
            return Err(HistoryError::Expired);
        }
        Ok(self
            .events
            .iter()
            .filter(|event| event.position > cursor)
            .take(limit.get())
            .collect())
    }

    /// Returns the highest assigned position.
    #[must_use]
    pub const fn latest(&self) -> u64 {
        self.latest
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retains_recent_events_and_rejects_expired_or_future_cursors() {
        let size = NonZeroUsize::new(2).expect("positive page size");
        let mut history = EventHistory::new(size);
        assert_eq!(
            history.after(0, size).expect("empty history page"),
            [] as [&HistoryEvent<char>; 0]
        );
        assert_eq!(history.append('a'), Ok(1));
        assert_eq!(history.append('b'), Ok(2));
        assert_eq!(history.append('c'), Ok(3));
        assert_eq!(history.after(0, size), Err(HistoryError::Expired));
        let events = history
            .after(1, NonZeroUsize::MIN)
            .expect("retained event page");
        assert_eq!(events[0].event, 'b');
        assert_eq!(
            history.after(2, size).expect("latest event page")[0].event,
            'c'
        );
        assert_eq!(
            history.after(3, size).expect("page at endpoint"),
            [] as [&HistoryEvent<char>; 0]
        );
        assert_eq!(history.after(4, size), Err(HistoryError::Future));
    }
}
