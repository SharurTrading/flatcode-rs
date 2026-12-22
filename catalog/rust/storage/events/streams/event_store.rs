//! An in-memory event store with optimistic-concurrency appends and global order.

use std::collections::HashMap;
use std::error::Error;
use std::fmt;
use std::hash::Hash;

/// The stream state an append expects. A stream version is its event count.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ExpectedVersion {
    /// Append regardless of the current version.
    Any,
    /// Append only if the stream does not exist yet (version 0).
    NoStream,
    /// Append only if the current version equals this value exactly.
    Exact(u64),
}

/// A failed append; every variant returns the caller's events unchanged.
#[derive(Debug, PartialEq)]
pub enum AppendError<E> {
    /// The batch contained no events.
    EmptyBatch {
        /// The (empty) batch, returned for a uniform error shape.
        events: Vec<E>,
    },
    /// The stream is not at the expected version.
    WrongVersion {
        /// The version expectation that was not met.
        expected: ExpectedVersion,
        /// The stream's actual version.
        actual: u64,
        /// The rejected batch.
        events: Vec<E>,
    },
}

impl<E: fmt::Debug> fmt::Display for AppendError<E> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyBatch { .. } => formatter.write_str("cannot append an empty event batch"),
            Self::WrongVersion {
                expected, actual, ..
            } => write!(
                formatter,
                "stream is at version {actual}, not the expected {expected:?}"
            ),
        }
    }
}

impl<E: fmt::Debug> Error for AppendError<E> {}

/// Streams of events with per-stream versions and one global append order.
///
/// Stream versions count events, so the first event of a stream is at version 1 and an
/// absent stream is at version 0. Global positions are likewise 1-based in append order.
#[derive(Debug)]
pub struct EventStore<S, E> {
    streams: HashMap<S, Vec<E>>,
    global: Vec<(S, usize)>,
}

impl<S, E> Default for EventStore<S, E> {
    fn default() -> Self {
        Self {
            streams: HashMap::new(),
            global: Vec::new(),
        }
    }
}

impl<S: Eq + Hash + Clone, E> EventStore<S, E> {
    /// Creates an empty store.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Appends a batch to one stream and returns its new version.
    ///
    /// # Errors
    ///
    /// Returns [`AppendError::EmptyBatch`] for an empty batch and
    /// [`AppendError::WrongVersion`] when the expectation is not met; both hand the
    /// batch back and leave the store unchanged.
    #[allow(clippy::needless_pass_by_value)]
    pub fn append(
        &mut self,
        stream: S,
        expected_version: ExpectedVersion,
        events: Vec<E>,
    ) -> Result<u64, AppendError<E>> {
        if events.is_empty() {
            return Err(AppendError::EmptyBatch { events });
        }
        let actual = self.stream_version(&stream);
        let satisfied = match expected_version {
            ExpectedVersion::Any => true,
            ExpectedVersion::NoStream => actual == 0,
            ExpectedVersion::Exact(version) => actual == version,
        };
        if !satisfied {
            return Err(AppendError::WrongVersion {
                expected: expected_version,
                actual,
                events,
            });
        }
        let entry = self.streams.entry(stream.clone()).or_default();
        let base = entry.len();
        for (offset, event) in events.into_iter().enumerate() {
            entry.push(event);
            self.global
                .push((stream.clone(), base.saturating_add(offset)));
        }
        Ok(u64::try_from(entry.len()).unwrap_or(u64::MAX))
    }

    /// Returns up to `max` events of one stream starting at `from_version`.
    ///
    /// Versions are 1-based positions within the stream; `from_version` 0 means the
    /// start. An absent stream or a start past its end yields an empty vector.
    #[must_use]
    pub fn read_stream(&self, stream: &S, from_version: u64, max: usize) -> Vec<&E> {
        let Some(events) = self.streams.get(stream) else {
            return Vec::new();
        };
        let start = usize::try_from(from_version.saturating_sub(1)).unwrap_or(usize::MAX);
        events.iter().skip(start).take(max).collect()
    }

    /// Returns a stream's version (its event count), or 0 when it is absent.
    #[must_use]
    pub fn stream_version(&self, stream: &S) -> u64 {
        self.streams
            .get(stream)
            .map_or(0, |events| u64::try_from(events.len()).unwrap_or(u64::MAX))
    }

    /// Returns up to `max` events across all streams starting at global position
    /// `from_position` (1-based; 0 means the start), in append order.
    #[must_use]
    pub fn read_all(&self, from_position: u64, max: usize) -> Vec<(u64, &S, &E)> {
        let start = usize::try_from(from_position.saturating_sub(1)).unwrap_or(usize::MAX);
        self.global
            .iter()
            .enumerate()
            .skip(start)
            .take(max)
            .filter_map(|(index, (stream, offset))| {
                let event = self.streams.get(stream)?.get(*offset)?;
                let position = u64::try_from(index).unwrap_or(u64::MAX).saturating_add(1);
                Some((position, stream, event))
            })
            .collect()
    }

    /// Returns the total number of events in every stream.
    #[must_use]
    pub fn total_events(&self) -> u64 {
        u64::try_from(self.global.len()).unwrap_or(u64::MAX)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn append_with_no_stream_creates_stream_at_batch_version() {
        let mut store = EventStore::new();
        assert_eq!(
            store.append("orders", ExpectedVersion::NoStream, vec!["placed", "paid"]),
            Ok(2)
        );
        assert_eq!(store.stream_version(&"orders"), 2);
        assert_eq!(store.stream_version(&"absent"), 0);
        assert_eq!(store.total_events(), 2);
    }

    #[test]
    fn exact_version_append_succeeds_and_stale_expectation_returns_events() {
        let mut store = EventStore::new();
        assert_eq!(store.append("s", ExpectedVersion::Any, vec![1, 2]), Ok(2));
        assert_eq!(
            store.append("s", ExpectedVersion::Exact(1), vec![3]),
            Err(AppendError::WrongVersion {
                expected: ExpectedVersion::Exact(1),
                actual: 2,
                events: vec![3],
            })
        );
        assert_eq!(store.append("s", ExpectedVersion::Exact(2), vec![3]), Ok(3));
    }

    #[test]
    fn no_stream_on_existing_stream_and_empty_batch_return_events() {
        let mut store = EventStore::new();
        assert_eq!(store.append("s", ExpectedVersion::Any, vec![9]), Ok(1));
        assert_eq!(
            store.append("s", ExpectedVersion::NoStream, vec![10]),
            Err(AppendError::WrongVersion {
                expected: ExpectedVersion::NoStream,
                actual: 1,
                events: vec![10],
            })
        );
        assert_eq!(
            store.append("s", ExpectedVersion::Any, Vec::<i32>::new()),
            Err(AppendError::EmptyBatch { events: Vec::new() })
        );
        assert_eq!(store.total_events(), 1);
    }

    #[test]
    fn read_stream_uses_one_based_versions_and_honours_max() {
        let mut store = EventStore::new();
        store
            .append("s", ExpectedVersion::Any, vec![10, 20, 30, 40])
            .expect("append batch");
        assert_eq!(store.read_stream(&"s", 0, 10), [&10, &20, &30, &40]);
        assert_eq!(store.read_stream(&"s", 3, 10), [&30, &40]);
        assert_eq!(store.read_stream(&"s", 2, 1), [&20]);
        assert_eq!(store.read_stream(&"s", 5, 10), Vec::<&i32>::new());
        assert_eq!(store.read_stream(&"absent", 0, 10), Vec::<&i32>::new());
    }

    #[test]
    fn read_all_returns_global_append_order_across_streams() {
        let mut store = EventStore::new();
        store
            .append("a", ExpectedVersion::Any, vec!["a1"])
            .expect("append a1");
        store
            .append("b", ExpectedVersion::Any, vec!["b1", "b2"])
            .expect("append b batch");
        store
            .append("a", ExpectedVersion::Any, vec!["a2"])
            .expect("append a2");
        assert_eq!(
            store.read_all(0, 10),
            [
                (1, &"a", &"a1"),
                (2, &"b", &"b1"),
                (3, &"b", &"b2"),
                (4, &"a", &"a2"),
            ]
        );
        assert_eq!(store.read_all(3, 1), [(3, &"b", &"b2")]);
        assert_eq!(store.read_all(5, 10), Vec::new());
    }

    #[test]
    fn error_messages_name_the_failure() {
        assert_eq!(
            AppendError::<i32>::EmptyBatch { events: Vec::new() }.to_string(),
            "cannot append an empty event batch"
        );
        assert_eq!(
            AppendError::WrongVersion {
                expected: ExpectedVersion::Exact(1),
                actual: 2,
                events: vec![3],
            }
            .to_string(),
            "stream is at version 2, not the expected Exact(1)"
        );
    }
}
