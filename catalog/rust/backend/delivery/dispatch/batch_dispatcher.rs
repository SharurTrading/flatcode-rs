//! Sends batches flushed by a [`BatchBuffer`], returning failed batches to the caller.

use std::fmt;

use crate::batch_buffer::{BatchBuffer, BatchConfigError};

/// What happened when an item was offered to the dispatcher.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OfferOutcome {
    /// The item is pending in the current partial batch.
    Buffered,
    /// A batch including this item was sent successfully.
    Dispatched {
        /// Number of items in the sent batch.
        batch_len: usize,
    },
}

/// Why an offer or poll did not complete.
#[derive(Debug, PartialEq, Eq)]
pub enum DispatchError<T, E> {
    /// The offered item's timestamp moved backward; it was not buffered.
    ItemRejected {
        /// The rejected item, returned for retry at a valid tick.
        item: T,
    },
    /// A poll timestamp moved backward; buffered state is unchanged.
    ClockMovedBackward,
    /// The send callback failed; the batch was not rebuffered.
    SendFailed {
        /// The full batch that could not be sent.
        batch: Vec<T>,
        /// Error reported by the send callback.
        error: E,
    },
}

impl<T, E> fmt::Display for DispatchError<T, E> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ItemRejected { .. } | Self::ClockMovedBackward => {
                formatter.write_str("batch clock moved backward")
            }
            Self::SendFailed { .. } => formatter.write_str("batch send failed"),
        }
    }
}

/// Buffers items with [`BatchBuffer`] and hands each flushed batch to a sender.
///
/// The sender takes ownership of the batch and either confirms delivery or
/// hands the batch back with its error as `Err((batch, error))`. A failed
/// batch is never silently rebuffered: it is returned inside
/// [`DispatchError::SendFailed`] and the caller owns retry, dead-lettering
/// or dropping it. Ticks follow the buffer's nondecreasing caller clock.
#[derive(Debug)]
pub struct BatchDispatcher<T> {
    buffer: BatchBuffer<T>,
}

impl<T> BatchDispatcher<T> {
    /// Creates a dispatcher with the buffer's positive item and age limits.
    ///
    /// # Errors
    /// Returns [`BatchConfigError::ZeroItems`] if `max_items` is zero, or
    /// [`BatchConfigError::ZeroAge`] if `max_age_ticks` is zero.
    pub fn new(max_items: usize, max_age_ticks: u64) -> Result<Self, BatchConfigError> {
        Ok(Self {
            buffer: BatchBuffer::new(max_items, max_age_ticks)?,
        })
    }

    /// Buffers an item, sending the batch synchronously if this item flushes it.
    ///
    /// # Errors
    /// Returns [`DispatchError::ItemRejected`] with the item if `now_tick`
    /// precedes the last observed tick, or [`DispatchError::SendFailed`]
    /// with the flushed batch and the sender's error if delivery fails.
    pub fn offer<E>(
        &mut self,
        item: T,
        now_tick: u64,
        send: &mut impl FnMut(Vec<T>) -> Result<(), (Vec<T>, E)>,
    ) -> Result<OfferOutcome, DispatchError<T, E>> {
        let flushed =
            self.buffer
                .push(item, now_tick)
                .map_err(|rejected| DispatchError::ItemRejected {
                    item: rejected.into_item(),
                })?;
        match flushed {
            None => Ok(OfferOutcome::Buffered),
            Some(batch) => Self::dispatch(batch, send),
        }
    }

    /// Sends the pending batch if its age has reached the configured limit.
    ///
    /// Returns `Ok(None)` when nothing was ripe to send.
    ///
    /// # Errors
    /// Returns [`DispatchError::ClockMovedBackward`] if `now_tick` precedes
    /// the last observed tick, or [`DispatchError::SendFailed`] with the
    /// flushed batch and the sender's error if delivery fails.
    pub fn poll<E>(
        &mut self,
        now_tick: u64,
        send: &mut impl FnMut(Vec<T>) -> Result<(), (Vec<T>, E)>,
    ) -> Result<Option<OfferOutcome>, DispatchError<T, E>> {
        let flushed = self
            .buffer
            .poll(now_tick)
            .map_err(|_| DispatchError::ClockMovedBackward)?;
        match flushed {
            None => Ok(None),
            Some(batch) => Self::dispatch(batch, send).map(Some),
        }
    }

    /// Returns the number of items in the current partial batch.
    #[must_use]
    pub fn len(&self) -> usize {
        self.buffer.len()
    }

    /// Returns whether no items are pending.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.buffer.is_empty()
    }

    fn dispatch<E>(
        batch: Vec<T>,
        send: &mut impl FnMut(Vec<T>) -> Result<(), (Vec<T>, E)>,
    ) -> Result<OfferOutcome, DispatchError<T, E>> {
        let batch_len = batch.len();
        send(batch).map_err(|(batch, error)| DispatchError::SendFailed { batch, error })?;
        Ok(OfferOutcome::Dispatched { batch_len })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mirrors_buffer_configuration_errors() {
        assert!(matches!(
            BatchDispatcher::<i32>::new(0, 1),
            Err(BatchConfigError::ZeroItems)
        ));
        assert!(matches!(
            BatchDispatcher::<i32>::new(1, 0),
            Err(BatchConfigError::ZeroAge)
        ));
    }

    #[test]
    fn buffers_below_the_size_limit_without_sending() {
        let mut dispatcher = BatchDispatcher::new(3, 100).expect("positive limits");
        let mut sends = 0_usize;
        let mut send = |_batch: Vec<i32>| -> Result<(), (Vec<i32>, &'static str)> {
            sends = sends.saturating_add(1);
            Ok(())
        };
        assert_eq!(
            dispatcher.offer(1, 0, &mut send),
            Ok(OfferOutcome::Buffered)
        );
        assert_eq!(
            dispatcher.offer(2, 1, &mut send),
            Ok(OfferOutcome::Buffered)
        );
        assert_eq!(sends, 0);
        assert_eq!(dispatcher.len(), 2);
        assert!(!dispatcher.is_empty());
    }

    #[test]
    fn reaching_the_size_limit_dispatches_the_batch() {
        let mut dispatcher = BatchDispatcher::new(2, 100).expect("positive limits");
        let mut delivered: Vec<Vec<i32>> = Vec::new();
        let mut send = |batch: Vec<i32>| -> Result<(), (Vec<i32>, &'static str)> {
            delivered.push(batch);
            Ok(())
        };
        assert_eq!(
            dispatcher.offer(1, 0, &mut send),
            Ok(OfferOutcome::Buffered)
        );
        assert_eq!(
            dispatcher.offer(2, 1, &mut send),
            Ok(OfferOutcome::Dispatched { batch_len: 2 })
        );
        assert_eq!(delivered, vec![vec![1, 2]]);
        assert!(dispatcher.is_empty());
    }

    #[test]
    fn poll_dispatches_only_once_the_age_limit_is_reached() {
        let mut dispatcher = BatchDispatcher::new(10, 5).expect("positive limits");
        let mut delivered: Vec<Vec<i32>> = Vec::new();
        let mut send = |batch: Vec<i32>| -> Result<(), (Vec<i32>, &'static str)> {
            delivered.push(batch);
            Ok(())
        };
        dispatcher.offer(7, 10, &mut send).expect("item buffers");
        assert_eq!(dispatcher.poll(14, &mut send), Ok(None));
        assert_eq!(
            dispatcher.poll(15, &mut send),
            Ok(Some(OfferOutcome::Dispatched { batch_len: 1 }))
        );
        assert_eq!(dispatcher.poll(20, &mut send), Ok(None));
        assert_eq!(delivered, vec![vec![7]]);
    }

    #[test]
    fn failed_send_returns_the_batch_without_rebuffering() {
        let mut dispatcher = BatchDispatcher::new(2, 100).expect("positive limits");
        let mut failing =
            |batch: Vec<i32>| -> Result<(), (Vec<i32>, &'static str)> { Err((batch, "down")) };
        dispatcher.offer(1, 0, &mut failing).expect("item buffers");
        assert_eq!(
            dispatcher.offer(2, 1, &mut failing),
            Err(DispatchError::SendFailed {
                batch: vec![1, 2],
                error: "down"
            })
        );
        assert!(dispatcher.is_empty());
    }

    #[test]
    fn failed_poll_send_also_returns_the_batch() {
        let mut dispatcher = BatchDispatcher::new(10, 5).expect("positive limits");
        let mut ok_send = |_batch: Vec<i32>| -> Result<(), (Vec<i32>, &'static str)> { Ok(()) };
        let mut failing =
            |batch: Vec<i32>| -> Result<(), (Vec<i32>, &'static str)> { Err((batch, "down")) };
        dispatcher.offer(3, 0, &mut ok_send).expect("item buffers");
        assert_eq!(
            dispatcher.poll(5, &mut failing),
            Err(DispatchError::SendFailed {
                batch: vec![3],
                error: "down"
            })
        );
        assert!(dispatcher.is_empty());
    }

    #[test]
    fn backward_clock_rejects_offered_item_and_poll() {
        let mut dispatcher = BatchDispatcher::new(3, 100).expect("positive limits");
        let mut send = |_batch: Vec<i32>| -> Result<(), (Vec<i32>, &'static str)> { Ok(()) };
        dispatcher.offer(1, 10, &mut send).expect("item buffers");
        assert_eq!(
            dispatcher.offer(2, 9, &mut send),
            Err(DispatchError::ItemRejected { item: 2 })
        );
        assert_eq!(dispatcher.len(), 1);
        assert_eq!(
            dispatcher.poll(9, &mut send),
            Err(DispatchError::ClockMovedBackward)
        );
        assert_eq!(dispatcher.len(), 1);
    }
}
