//! Item batching with size and age triggers driven by explicit timestamps.

use std::fmt;
use std::mem;

/// Invalid batch configuration.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BatchConfigError {
    /// The maximum item count must be positive.
    ZeroItems,
    /// The maximum batch age must be positive.
    ZeroAge,
}

impl fmt::Display for BatchConfigError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ZeroItems => formatter.write_str("batch size must be positive"),
            Self::ZeroAge => formatter.write_str("batch age must be positive"),
        }
    }
}

impl std::error::Error for BatchConfigError {}

/// The supplied timestamp precedes the last observed time.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClockMovedBackward;

impl fmt::Display for ClockMovedBackward {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("batch clock moved backward")
    }
}

impl std::error::Error for ClockMovedBackward {}

/// An item rejected because its timestamp moved backward.
#[derive(Debug, PartialEq, Eq)]
pub struct PushError<T> {
    item: T,
}

impl<T> PushError<T> {
    /// Recovers the rejected item.
    pub fn into_item(self) -> T {
        self.item
    }
}

impl<T> fmt::Display for PushError<T> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("batch clock moved backward")
    }
}

impl<T: fmt::Debug> std::error::Error for PushError<T> {}

/// Accumulates items until the configured size or age is reached.
///
/// Age is measured from the first pending item, using caller-supplied
/// nondecreasing clock ticks. Batches preserve insertion order
/// and are returned to the caller, which owns delivery and retry handling.
/// There is no background timer. Use `push` as items arrive and `poll` to
/// flush by age when there are no arrivals. Pending batches are item-bounded.
#[derive(Debug)]
pub struct BatchBuffer<T> {
    max_items: usize,
    max_age_ticks: u64,
    items: Vec<T>,
    started_at: Option<u64>,
    last_observed_tick: Option<u64>,
}

impl<T> BatchBuffer<T> {
    /// Creates an empty buffer with positive item and age limits.
    ///
    /// # Errors
    /// Returns an error if either limit is zero.
    pub fn new(max_items: usize, max_age_ticks: u64) -> Result<Self, BatchConfigError> {
        if max_items == 0 {
            return Err(BatchConfigError::ZeroItems);
        }
        if max_age_ticks == 0 {
            return Err(BatchConfigError::ZeroAge);
        }
        Ok(Self {
            max_items,
            max_age_ticks,
            items: Vec::new(),
            started_at: None,
            last_observed_tick: None,
        })
    }

    /// Appends an item, returning a full or aged batch when ready.
    ///
    /// An arrival at or after the age boundary is included in the batch
    /// that is flushed. A flush leaves the buffer empty for the next batch.
    ///
    /// # Errors
    /// If time regresses, returns the rejected item without changing state.
    pub fn push(&mut self, item: T, now_tick: u64) -> Result<Option<Vec<T>>, PushError<T>> {
        if self.observe_time(now_tick).is_err() {
            return Err(PushError { item });
        }
        if self.items.is_empty() {
            self.started_at = Some(now_tick);
        }
        self.items.push(item);
        Ok(self.flush_if_ready(now_tick))
    }

    /// Returns a pending batch if its age has reached the configured limit.
    ///
    /// Polling an empty buffer or one below the age limit returns `None`.
    /// Successful polls advance the last observed time even when idle.
    ///
    /// # Errors
    /// Returns an error without changing state if time regresses.
    pub fn poll(&mut self, now_tick: u64) -> Result<Option<Vec<T>>, ClockMovedBackward> {
        self.observe_time(now_tick)?;
        Ok(self.flush_if_ready(now_tick))
    }

    /// Returns the pending item count.
    #[must_use]
    pub fn len(&self) -> usize {
        self.items.len()
    }

    /// Returns whether there are no pending items.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    fn observe_time(&mut self, now_tick: u64) -> Result<(), ClockMovedBackward> {
        if self
            .last_observed_tick
            .is_some_and(|last_tick| now_tick < last_tick)
        {
            return Err(ClockMovedBackward);
        }
        self.last_observed_tick = Some(now_tick);
        Ok(())
    }

    fn flush_if_ready(&mut self, now_tick: u64) -> Option<Vec<T>> {
        let started_at = self.started_at?;
        if self.items.len() < self.max_items
            && now_tick.saturating_sub(started_at) < self.max_age_ticks
        {
            return None;
        }
        self.started_at = None;
        Some(mem::take(&mut self.items))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_zero_size_or_age() {
        assert!(matches!(
            BatchBuffer::<String>::new(0, 1),
            Err(BatchConfigError::ZeroItems)
        ));
        assert!(matches!(
            BatchBuffer::<String>::new(1, 0),
            Err(BatchConfigError::ZeroAge)
        ));
    }

    #[test]
    fn full_batch_flushes_after_rejected_item_is_retried() {
        let mut buffer = BatchBuffer::new(3, 10).expect("positive size and age limit");
        assert!(buffer.is_empty());
        assert_eq!(buffer.poll(1), Ok(None));
        assert_eq!(buffer.push(String::from("first"), 1), Ok(None));
        assert_eq!(buffer.push(String::from("second"), 5), Ok(None));
        assert_eq!(buffer.len(), 2);

        let rejected = buffer
            .push(String::from("third"), 4)
            .expect_err("clock moved backward");
        assert_eq!(buffer.len(), 2);
        assert_eq!(buffer.poll(4), Err(ClockMovedBackward));
        assert_eq!(
            buffer.push(rejected.into_item(), 5),
            Ok(Some(vec![
                String::from("first"),
                String::from("second"),
                String::from("third")
            ]))
        );
        assert!(buffer.is_empty());
    }

    #[test]
    fn push_at_age_limit_flushes_batch_including_new_item() {
        let mut buffer = BatchBuffer::new(3, 10).expect("positive size and age limit");
        assert_eq!(buffer.poll(7), Ok(None));
        assert_eq!(buffer.push(String::from("first"), 7), Ok(None));
        assert_eq!(buffer.poll(16), Ok(None));
        assert_eq!(
            buffer.push(String::from("second"), 17),
            Ok(Some(vec![String::from("first"), String::from("second")]))
        );
    }

    #[test]
    fn poll_at_age_limit_flushes_once_and_tracks_clock() {
        let mut buffer = BatchBuffer::new(3, 10).expect("positive size and age limit");
        assert_eq!(buffer.push(String::from("first"), 17), Ok(None));
        assert_eq!(buffer.push(String::from("second"), 26), Ok(None));
        assert_eq!(
            buffer.poll(27),
            Ok(Some(vec![String::from("first"), String::from("second")]))
        );
        assert_eq!(buffer.poll(27), Ok(None));
        assert_eq!(buffer.poll(26), Err(ClockMovedBackward));
        assert!(buffer.is_empty());
    }

    #[test]
    fn single_item_batch_flushes_each_push() {
        let mut single = BatchBuffer::new(1, 10).expect("positive batch size and age limit");
        assert_eq!(single.push(1, u64::MAX), Ok(Some(vec![1])));
        assert_eq!(single.push(2, u64::MAX), Ok(Some(vec![2])));
    }

    #[test]
    fn maximum_age_does_not_overflow() {
        let mut long = BatchBuffer::new(3, u64::MAX).expect("positive batch size and age limit");
        assert_eq!(long.push(1, 0), Ok(None));
        assert_eq!(long.poll(u64::MAX), Ok(Some(vec![1])));
        assert_eq!(long.push(2, u64::MAX), Ok(None));
        assert_eq!(long.poll(u64::MAX), Ok(None));
    }
}
