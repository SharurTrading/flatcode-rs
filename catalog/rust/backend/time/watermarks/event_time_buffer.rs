//! Hold out-of-order events until an advancing event-time watermark releases an ordered prefix.

use std::collections::{BTreeMap, VecDeque};

/// Reason an event was not accepted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rejection {
    /// The event is at or before the watermark.
    Late,
    /// The configured buffer limit has been reached.
    Full,
}

/// Rejected event together with its retained payload.
#[derive(Debug, PartialEq, Eq)]
pub struct RejectedEvent<T> {
    /// Original timestamp.
    pub timestamp: u64,
    /// Original owned event.
    pub value: T,
    /// Why admission failed.
    pub reason: Rejection,
}

/// A watermark attempted to move backward.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WatermarkError;

/// Bounded ordered buffer using caller-defined event ticks.
pub struct EventTimeBuffer<T> {
    limit: usize,
    len: usize,
    watermark: Option<u64>,
    events: BTreeMap<u64, VecDeque<T>>,
}

impl<T> EventTimeBuffer<T> {
    /// Create an empty buffer with a maximum retained event count.
    #[must_use]
    pub fn new(capacity: usize) -> Self {
        Self {
            limit: capacity,
            len: 0,
            watermark: None,
            events: BTreeMap::new(),
        }
    }

    /// Admit one owned event.
    ///
    /// # Errors
    /// A late or excess event is rejected with its original value.
    pub fn push(&mut self, timestamp: u64, value: T) -> Result<(), RejectedEvent<T>> {
        if self
            .watermark
            .is_some_and(|watermark| timestamp <= watermark)
        {
            return Err(RejectedEvent {
                timestamp,
                value,
                reason: Rejection::Late,
            });
        }
        if self.len >= self.limit {
            return Err(RejectedEvent {
                timestamp,
                value,
                reason: Rejection::Full,
            });
        }
        self.events.entry(timestamp).or_default().push_back(value);
        self.len = self.len.saturating_add(1);
        Ok(())
    }

    /// Advance the inclusive watermark and release the ordered prefix.
    ///
    /// # Errors
    /// A backward watermark leaves all state unchanged.
    pub fn advance(&mut self, watermark: u64) -> Result<Vec<(u64, T)>, WatermarkError> {
        if self.watermark.is_some_and(|prior| watermark < prior) {
            return Err(WatermarkError);
        }
        let mut released = Vec::new();
        while self
            .events
            .first_key_value()
            .is_some_and(|(&timestamp, _)| timestamp <= watermark)
        {
            if let Some((timestamp, values)) = self.events.pop_first() {
                self.len = self.len.saturating_sub(values.len());
                released.extend(values.into_iter().map(|value| (timestamp, value)));
            }
        }
        self.watermark = Some(watermark);
        Ok(released)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn releases_event_time_order_and_tied_arrival_order() {
        let mut buffer = EventTimeBuffer::new(4);
        assert_eq!(buffer.push(5, "late in time"), Ok(()));
        assert_eq!(buffer.push(3, "first"), Ok(()));
        assert_eq!(buffer.push(3, "second"), Ok(()));
        assert_eq!(buffer.advance(3), Ok(vec![(3, "first"), (3, "second")]));
        assert_eq!(buffer.advance(10), Ok(vec![(5, "late in time")]));
    }

    #[test]
    fn rejects_late_and_full_events_without_losing_values() {
        let mut buffer = EventTimeBuffer::new(1);
        assert_eq!(buffer.push(5, "a"), Ok(()));
        assert_eq!(
            buffer.push(6, "b"),
            Err(RejectedEvent {
                timestamp: 6,
                value: "b",
                reason: Rejection::Full
            })
        );
        assert_eq!(buffer.advance(5), Ok(vec![(5, "a")]));
        assert_eq!(
            buffer.push(5, "c"),
            Err(RejectedEvent {
                timestamp: 5,
                value: "c",
                reason: Rejection::Late
            })
        );
        assert_eq!(buffer.push(6, "b"), Ok(()));
    }

    #[test]
    fn rejects_backward_watermark_without_mutation() {
        let mut buffer = EventTimeBuffer::new(2);
        assert_eq!(buffer.advance(4), Ok(vec![]));
        assert_eq!(buffer.push(8, 1), Ok(()));
        assert_eq!(buffer.advance(3), Err(WatermarkError));
        assert_eq!(buffer.advance(8), Ok(vec![(8, 1)]));
    }
}
