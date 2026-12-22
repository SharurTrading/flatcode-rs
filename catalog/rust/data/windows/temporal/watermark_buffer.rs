//! Event-time watermark buffer releasing out-of-order events in `(timestamp, arrival_seq)` order.
//!
//! ```rust
//! use app_components::watermark_buffer::WatermarkBuffer;
//!
//! let mut buffer = WatermarkBuffer::new();
//! let event = buffer.push(20, "b");
//! assert_eq!(
//!     event,
//!     Ok(app_components::watermark_buffer::WatermarkIngest::Buffered { arrival_seq: 0 })
//! );
//! let event = buffer.push(10, "a");
//! assert_eq!(
//!     event,
//!     Ok(app_components::watermark_buffer::WatermarkIngest::Buffered { arrival_seq: 1 })
//! );
//! let event = buffer.push(20, "c");
//! assert_eq!(
//!     event,
//!     Ok(app_components::watermark_buffer::WatermarkIngest::Buffered { arrival_seq: 2 })
//! );
//! let ready = buffer.advance_watermark(20);
//! assert!(matches!(ready, Ok(events) if events.len() == 1 && events[0].payload == "a"));
//! assert_eq!(buffer.pending_len(), 2);
//! ```

use std::collections::BTreeMap;

/// Event tagged with its event timestamp and monotonic arrival sequence number.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SequencedEvent<T> {
    /// Event-time tick supplied on ingest.
    pub timestamp: u64,
    /// Zero-based monotonic sequence assigned at arrival.
    pub arrival_seq: u64,
    /// Caller payload.
    pub payload: T,
}

/// Outcome of pushing one event into a [`WatermarkBuffer`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum WatermarkIngest<T> {
    /// Event was buffered for release when the watermark advances past `timestamp`.
    Buffered {
        /// Assigned arrival sequence number.
        arrival_seq: u64,
    },
    /// Event arrived strictly before the current watermark (`timestamp < watermark`).
    Late {
        /// Rejected late event with its assigned arrival sequence number.
        event: SequencedEvent<T>,
    },
}

/// An event rejected because all arrival sequence numbers have been used.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SequenceOverflow<T> {
    /// Event-time tick supplied on ingest.
    pub timestamp: u64,
    /// Unconsumed event, available for recovery.
    pub payload: T,
}

/// Error returned when moving the watermark backward.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WatermarkError {
    /// Proposed watermark was smaller than the current watermark.
    NonMonotonicWatermark {
        /// Active watermark tick.
        current: u64,
        /// Rejected proposed watermark tick.
        proposed: u64,
    },
}

/// Buffers out-of-order `(timestamp, payload)` events until the watermark passes them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WatermarkBuffer<T> {
    watermark: u64,
    next_seq: Option<u64>,
    late_count: u64,
    pending: BTreeMap<(u64, u64), T>,
}

impl<T> Default for WatermarkBuffer<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> WatermarkBuffer<T> {
    /// Creates an empty buffer with watermark `0` and arrival sequence `0`.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            watermark: 0,
            next_seq: Some(0),
            late_count: 0,
            pending: BTreeMap::new(),
        }
    }

    /// Ingests one event, buffering it if `timestamp >= watermark` or returning it as late.
    ///
    /// # Errors
    /// Returns the original event in [`SequenceOverflow`] after assigning sequence `u64::MAX`.
    pub fn push(
        &mut self,
        timestamp: u64,
        payload: T,
    ) -> Result<WatermarkIngest<T>, SequenceOverflow<T>> {
        let Some(arrival_seq) = self.next_seq else {
            return Err(SequenceOverflow { timestamp, payload });
        };
        self.next_seq = arrival_seq.checked_add(1);
        if timestamp < self.watermark {
            self.late_count = self.late_count.saturating_add(1);
            return Ok(WatermarkIngest::Late {
                event: SequencedEvent {
                    timestamp,
                    arrival_seq,
                    payload,
                },
            });
        }
        self.pending.insert((timestamp, arrival_seq), payload);
        Ok(WatermarkIngest::Buffered { arrival_seq })
    }

    /// Advances the watermark to `tick` and releases all events with `timestamp < tick`.
    ///
    /// Ready events are returned in ascending `(timestamp, arrival_seq)` order.
    /// Events with `timestamp == tick` remain buffered.
    ///
    /// # Errors
    /// Returns [`WatermarkError::NonMonotonicWatermark`] if `tick < self.watermark()`.
    pub fn advance_watermark(
        &mut self,
        tick: u64,
    ) -> Result<Vec<SequencedEvent<T>>, WatermarkError> {
        if tick < self.watermark {
            return Err(WatermarkError::NonMonotonicWatermark {
                current: self.watermark,
                proposed: tick,
            });
        }
        self.watermark = tick;
        let kept = self.pending.split_off(&(tick, 0));
        let ready = std::mem::replace(&mut self.pending, kept);
        Ok(ready
            .into_iter()
            .map(|((timestamp, arrival_seq), payload)| SequencedEvent {
                timestamp,
                arrival_seq,
                payload,
            })
            .collect())
    }

    /// Drains all remaining buffered events in ascending `(timestamp, arrival_seq)` order.
    #[must_use]
    pub fn drain_all(&mut self) -> Vec<SequencedEvent<T>> {
        std::mem::take(&mut self.pending)
            .into_iter()
            .map(|((timestamp, arrival_seq), payload)| SequencedEvent {
                timestamp,
                arrival_seq,
                payload,
            })
            .collect()
    }

    /// Current watermark tick.
    #[must_use]
    pub const fn watermark(&self) -> u64 {
        self.watermark
    }

    /// Number of events currently buffered awaiting release.
    #[must_use]
    pub fn pending_len(&self) -> usize {
        self.pending.len()
    }

    /// Total number of late events rejected so far (`timestamp < watermark`).
    #[must_use]
    pub const fn late_count(&self) -> u64 {
        self.late_count
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn releases_events_in_timestamp_then_arrival_order_and_flags_late() {
        let mut buffer = WatermarkBuffer::new();
        assert_eq!(
            buffer.push(15, "t15-0"),
            Ok(WatermarkIngest::Buffered { arrival_seq: 0 })
        );
        assert_eq!(
            buffer.push(10, "t10-1"),
            Ok(WatermarkIngest::Buffered { arrival_seq: 1 })
        );
        assert_eq!(
            buffer.push(10, "t10-2"),
            Ok(WatermarkIngest::Buffered { arrival_seq: 2 })
        );
        assert_eq!(
            buffer.push(20, "t20-3"),
            Ok(WatermarkIngest::Buffered { arrival_seq: 3 })
        );

        let released = buffer.advance_watermark(20).expect("monotonic advance");
        assert_eq!(
            released,
            [
                SequencedEvent {
                    timestamp: 10,
                    arrival_seq: 1,
                    payload: "t10-1"
                },
                SequencedEvent {
                    timestamp: 10,
                    arrival_seq: 2,
                    payload: "t10-2"
                },
                SequencedEvent {
                    timestamp: 15,
                    arrival_seq: 0,
                    payload: "t15-0"
                },
            ]
        );
        assert_eq!(buffer.pending_len(), 1);
        assert_eq!(
            buffer.push(19, "late"),
            Ok(WatermarkIngest::Late {
                event: SequencedEvent {
                    timestamp: 19,
                    arrival_seq: 4,
                    payload: "late",
                },
            })
        );
        assert_eq!(
            buffer.push(20, "on-time"),
            Ok(WatermarkIngest::Buffered { arrival_seq: 5 })
        );
        assert_eq!(buffer.late_count(), 1);
        assert_eq!(buffer.watermark(), 20);

        let tail = buffer.drain_all();
        assert_eq!(
            tail,
            [
                SequencedEvent {
                    timestamp: 20,
                    arrival_seq: 3,
                    payload: "t20-3"
                },
                SequencedEvent {
                    timestamp: 20,
                    arrival_seq: 5,
                    payload: "on-time"
                },
            ]
        );
        assert_eq!(buffer.pending_len(), 0);
    }

    #[test]
    fn rejects_backward_watermark_and_allows_idempotent_tick() {
        let mut buffer: WatermarkBuffer<&str> = WatermarkBuffer::new();
        assert_eq!(buffer.advance_watermark(10), Ok(vec![]));
        assert_eq!(buffer.advance_watermark(10), Ok(vec![]));
        assert_eq!(
            buffer.advance_watermark(9),
            Err(WatermarkError::NonMonotonicWatermark {
                current: 10,
                proposed: 9,
            })
        );
        assert_eq!(buffer.watermark(), 10);
    }

    #[test]
    fn last_sequence_is_usable_and_the_next_event_is_returned_intact() {
        let mut buffer = WatermarkBuffer {
            next_seq: Some(u64::MAX),
            ..WatermarkBuffer::new()
        };
        assert_eq!(
            buffer.push(10, String::from("accepted")),
            Ok(WatermarkIngest::Buffered {
                arrival_seq: u64::MAX
            })
        );
        assert_eq!(
            buffer.push(10, String::from("retry")),
            Err(SequenceOverflow {
                timestamp: 10,
                payload: String::from("retry")
            })
        );
        assert_eq!(
            buffer.drain_all(),
            [SequencedEvent {
                timestamp: 10,
                arrival_seq: u64::MAX,
                payload: String::from("accepted")
            }]
        );
    }

    #[test]
    fn handles_max_tick_watermark_and_empty_drain() {
        let mut buffer = WatermarkBuffer::new();
        assert_eq!(
            buffer.push(u64::MAX, 1),
            Ok(WatermarkIngest::Buffered { arrival_seq: 0 })
        );
        assert_eq!(buffer.advance_watermark(u64::MAX), Ok(vec![]));
        assert_eq!(buffer.pending_len(), 1);
        assert_eq!(
            buffer.drain_all(),
            [SequencedEvent {
                timestamp: u64::MAX,
                arrival_seq: 0,
                payload: 1
            }]
        );
        assert_eq!(buffer.drain_all(), []);
    }
}
