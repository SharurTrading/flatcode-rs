//! In-memory event streams with per-stream optimistic concurrency and global order.

use std::collections::BTreeMap;
use std::num::NonZeroUsize;

/// An event identified by both stream revision and global position.
#[derive(Debug, Eq, PartialEq)]
pub struct StreamEvent<K, T> {
    /// Stream key.
    pub stream: K,
    /// One-based per-stream revision.
    pub revision: u64,
    /// One-based global position.
    pub position: u64,
    /// Original event.
    pub event: T,
}

/// A multi-stream event append failure.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum StreamAppendError {
    /// The expected stream revision differs from its actual revision.
    Conflict,
    /// Event positions are exhausted.
    Exhausted,
    /// A batch cannot be empty.
    Empty,
}

/// Event log with indexes for stream revisions and global replay.
#[derive(Debug)]
pub struct StreamEvents<K, T> {
    revisions: BTreeMap<K, u64>,
    events: Vec<StreamEvent<K, T>>,
}

impl<K, T> Default for StreamEvents<K, T> {
    fn default() -> Self {
        Self {
            revisions: BTreeMap::new(),
            events: Vec::new(),
        }
    }
}

impl<K: Ord + Clone, T> StreamEvents<K, T> {
    /// Returns the latest revision in the given stream.
    #[must_use]
    pub fn revision(&self, stream: &K) -> u64 {
        self.revisions.get(stream).copied().unwrap_or(0)
    }

    /// Appends a batch to one stream, returning its new stream revision.
    ///
    /// # Errors
    ///
    /// On conflict, position exhaustion, or empty input, returns all original
    /// events without changing the log.
    pub fn append(
        &mut self,
        stream: &K,
        expected: u64,
        events: Vec<T>,
    ) -> Result<u64, (StreamAppendError, Vec<T>)> {
        if self.revision(stream) != expected {
            return Err((StreamAppendError::Conflict, events));
        }
        if events.is_empty() {
            return Err((StreamAppendError::Empty, events));
        }
        let Some(count) = u64::try_from(events.len()).ok() else {
            return Err((StreamAppendError::Exhausted, events));
        };
        let Some(final_revision) = expected.checked_add(count) else {
            return Err((StreamAppendError::Exhausted, events));
        };
        let Some(global) = u64::try_from(self.events.len()).ok() else {
            return Err((StreamAppendError::Exhausted, events));
        };
        let Some(final_position) = global.checked_add(count) else {
            return Err((StreamAppendError::Exhausted, events));
        };
        let revisions = (expected..final_revision).map(|revision| revision.saturating_add(1));
        let positions = (global..final_position).map(|position| position.saturating_add(1));
        self.events
            .extend(events.into_iter().zip(revisions.zip(positions)).map(
                |(event, (revision, position))| StreamEvent {
                    stream: stream.clone(),
                    revision,
                    position,
                    event,
                },
            ));
        self.revisions.insert(stream.clone(), final_revision);
        Ok(final_revision)
    }

    /// Reads up to a limit of events after a global position. Future cursors return empty.
    #[must_use]
    pub fn after(&self, cursor: u64, limit: NonZeroUsize) -> &[StreamEvent<K, T>] {
        let start = usize::try_from(cursor)
            .unwrap_or(usize::MAX)
            .min(self.events.len());
        let end = start.saturating_add(limit.get()).min(self.events.len());
        &self.events[start..end]
    }

    /// Iterates over events in one stream after a per-stream revision.
    pub fn stream_after<'a>(
        &'a self,
        stream: &'a K,
        revision: u64,
    ) -> impl Iterator<Item = &'a StreamEvent<K, T>> {
        self.events
            .iter()
            .filter(move |event| &event.stream == stream && event.revision > revision)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn streams_have_independent_revisions_and_ordered_global_positions() {
        let mut log = StreamEvents::default();
        let limit = NonZeroUsize::new(10).expect("positive page size");
        assert_eq!(log.append(&"a", 0, vec![1, 2]), Ok(2));
        assert_eq!(log.append(&"b", 0, vec![3]), Ok(1));
        assert_eq!(
            log.append(&"a", 1, vec![4]),
            Err((StreamAppendError::Conflict, vec![4]))
        );
        assert_eq!(
            log.append(&"a", 2, vec![]),
            Err((StreamAppendError::Empty, vec![]))
        );
        assert_eq!(log.append(&"a", 2, vec![4]), Ok(3));
        let page = log.after(1, limit);
        assert_eq!(
            page.iter().map(|event| event.position).collect::<Vec<_>>(),
            [2, 3, 4]
        );
        assert_eq!(
            log.stream_after(&"a", 1)
                .map(|event| event.event)
                .collect::<Vec<_>>(),
            [2, 4]
        );
        assert_eq!(log.after(u64::MAX, limit), []);
    }
}
