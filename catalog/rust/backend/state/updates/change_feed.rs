//! Bounded change feed with sequence cursors and lag detection.

use std::collections::VecDeque;
use std::fmt;

/// A feed must have positive capacity.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ZeroCapacity;

impl fmt::Display for ZeroCapacity {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("feed capacity must be positive")
    }
}

impl std::error::Error for ZeroCapacity {}

/// One page read from a [`ChangeFeed`].
#[derive(Debug)]
pub struct FeedBatch<'a, T> {
    entries: Vec<(u64, &'a T)>,
    next_cursor: u64,
    lagged: bool,
}

impl<'a, T> FeedBatch<'a, T> {
    /// Returned entries as `(sequence, value)` pairs in ascending sequence order.
    #[must_use]
    pub fn entries(&self) -> &[(u64, &'a T)] {
        &self.entries
    }

    /// Cursor to pass to the next read: the last returned sequence, or the
    /// input cursor when nothing was returned.
    #[must_use]
    pub const fn next_cursor(&self) -> u64 {
        self.next_cursor
    }

    /// Returns whether entries the cursor had not read were already evicted.
    #[must_use]
    pub const fn lagged(&self) -> bool {
        self.lagged
    }
}

/// Retains the most recent changes for cursor-based readers.
///
/// Each publish gets the next sequence starting from 1; sequence assignment
/// saturates at the largest `u64` instead of wrapping. Only the newest
/// `capacity` entries are kept, so a reader whose next unread sequence was
/// evicted is told through [`FeedBatch::lagged`] instead of silently
/// skipping entries.
///
/// ```
/// use app_components::change_feed::ChangeFeed;
/// let mut feed = ChangeFeed::new(2)?;
/// assert_eq!(feed.publish("a"), 1);
/// assert_eq!(feed.publish("b"), 2);
/// assert_eq!(feed.publish("c"), 3);
/// let batch = feed.read_since(0, 10);
/// assert!(batch.lagged());
/// assert_eq!(batch.next_cursor(), 3);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug)]
pub struct ChangeFeed<T> {
    capacity: usize,
    entries: VecDeque<(u64, T)>,
    next_sequence: u64,
}

impl<T> ChangeFeed<T> {
    /// Creates an empty feed retaining up to `capacity` entries.
    ///
    /// # Errors
    /// Returns an error if capacity is zero.
    pub fn new(capacity: usize) -> Result<Self, ZeroCapacity> {
        if capacity == 0 {
            return Err(ZeroCapacity);
        }
        Ok(Self {
            capacity,
            entries: VecDeque::new(),
            next_sequence: 1,
        })
    }

    /// Publishes `value` and returns its assigned sequence.
    ///
    /// The oldest entry is evicted when the feed is at capacity.
    pub fn publish(&mut self, value: T) -> u64 {
        let sequence = self.next_sequence;
        self.next_sequence = self.next_sequence.saturating_add(1);
        if self.entries.len() == self.capacity {
            self.entries.pop_front();
        }
        self.entries.push_back((sequence, value));
        sequence
    }

    /// Reads up to `max_entries` entries with a sequence above `cursor`.
    ///
    /// A `max_entries` of zero returns no entries but still reports lag.
    #[must_use]
    pub fn read_since(&self, cursor: u64, max_entries: usize) -> FeedBatch<'_, T> {
        let next_unread = cursor.saturating_add(1);
        let lagged = self
            .oldest_sequence()
            .is_some_and(|oldest| next_unread < oldest);
        let entries: Vec<(u64, &T)> = self
            .entries
            .iter()
            .filter(|(sequence, _)| *sequence > cursor)
            .take(max_entries)
            .map(|(sequence, value)| (*sequence, value))
            .collect();
        let next_cursor = entries.last().map_or(cursor, |(sequence, _)| *sequence);
        FeedBatch {
            entries,
            next_cursor,
            lagged,
        }
    }

    /// Returns the newest retained sequence, or zero when empty.
    #[must_use]
    pub fn latest_sequence(&self) -> u64 {
        self.entries.back().map_or(0, |(sequence, _)| *sequence)
    }

    /// Returns the oldest retained sequence, if any.
    #[must_use]
    pub fn oldest_sequence(&self) -> Option<u64> {
        self.entries.front().map(|(sequence, _)| *sequence)
    }

    /// Returns the number of retained entries.
    #[must_use]
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Returns whether no entries are retained.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_zero_capacity() {
        assert!(matches!(ChangeFeed::<String>::new(0), Err(ZeroCapacity)));
    }

    #[test]
    fn sequences_start_at_one_and_increase() {
        let mut feed = ChangeFeed::new(3).expect("positive capacity");
        assert_eq!(feed.latest_sequence(), 0);
        assert_eq!(feed.oldest_sequence(), None);
        assert!(feed.is_empty());
        assert_eq!(feed.publish("a"), 1);
        assert_eq!(feed.publish("b"), 2);
        assert_eq!(feed.latest_sequence(), 2);
        assert_eq!(feed.oldest_sequence(), Some(1));
        assert_eq!(feed.len(), 2);
    }

    #[test]
    fn reads_entries_after_the_cursor_in_order() {
        let mut feed = ChangeFeed::new(5).expect("positive capacity");
        feed.publish("a");
        feed.publish("b");
        feed.publish("c");
        let batch = feed.read_since(1, 10);
        let seen: Vec<(u64, &str)> = batch
            .entries()
            .iter()
            .map(|(sequence, value)| (*sequence, **value))
            .collect();
        assert_eq!(seen, [(2, "b"), (3, "c")]);
        assert_eq!(batch.next_cursor(), 3);
        assert!(!batch.lagged());
    }

    #[test]
    fn max_entries_pages_through_the_feed() {
        let mut feed = ChangeFeed::new(5).expect("positive capacity");
        feed.publish("a");
        feed.publish("b");
        feed.publish("c");
        let first = feed.read_since(0, 2);
        assert_eq!(first.entries().len(), 2);
        assert_eq!(first.next_cursor(), 2);
        let second = feed.read_since(first.next_cursor(), 2);
        assert_eq!(second.entries().len(), 1);
        assert_eq!(second.next_cursor(), 3);
        let done = feed.read_since(second.next_cursor(), 2);
        assert_eq!(done.entries(), []);
        assert_eq!(done.next_cursor(), 3);
        assert!(!done.lagged());
    }

    #[test]
    fn evicted_unread_entries_report_lag() {
        let mut feed = ChangeFeed::new(2).expect("positive capacity");
        feed.publish("a");
        feed.publish("b");
        feed.publish("c");
        assert_eq!(feed.oldest_sequence(), Some(2));
        let batch = feed.read_since(0, 10);
        assert!(batch.lagged());
        assert_eq!(batch.next_cursor(), 3);
        let caught_up = feed.read_since(1, 10);
        assert!(!caught_up.lagged());
    }

    #[test]
    fn zero_max_entries_still_reports_lag_and_keeps_cursor() {
        let mut feed = ChangeFeed::new(1).expect("positive capacity");
        feed.publish("a");
        feed.publish("b");
        let batch = feed.read_since(0, 0);
        assert_eq!(batch.entries(), []);
        assert_eq!(batch.next_cursor(), 0);
        assert!(batch.lagged());
    }

    #[test]
    fn cursor_at_the_latest_sequence_reads_nothing() {
        let mut feed = ChangeFeed::new(2).expect("positive capacity");
        feed.publish("a");
        let batch = feed.read_since(1, 10);
        assert_eq!(batch.entries(), []);
        assert_eq!(batch.next_cursor(), 1);
        assert!(!batch.lagged());
        let beyond = feed.read_since(99, 10);
        assert_eq!(beyond.entries(), []);
        assert_eq!(beyond.next_cursor(), 99);
        assert!(!beyond.lagged());
    }
}
