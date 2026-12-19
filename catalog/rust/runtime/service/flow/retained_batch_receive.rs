//! Accumulate a bounded batch without losing already received items on cancellation.
use std::{future::Future, num::NonZeroUsize};
use tokio::sync::mpsc;

/// Why collection stopped.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CollectionEnd {
    /// The accumulator reached capacity.
    Full,
    /// Input closed and all queued messages were consumed.
    Closed,
    /// Caller-provided deadline completed.
    Deadline,
}

/// A retained batch collector. Cancellation leaves previously consumed messages
/// in the owner, and pending receive cancellation leaves the channel unchanged.
#[derive(Debug)]
pub struct RetainedBatchReceive<T> {
    limit: NonZeroUsize,
    collected: Vec<T>,
}
impl<T> RetainedBatchReceive<T> {
    /// Creates an empty accumulator with a positive limit.
    #[must_use]
    pub fn new(limit: NonZeroUsize) -> Self {
        Self {
            limit,
            collected: Vec::new(),
        }
    }
    /// Fills the retained batch until full, closed, or deadline. Deadline has
    /// priority over another receive; already-full batches finish immediately.
    pub async fn collect(
        &mut self,
        receiver: &mut mpsc::Receiver<T>,
        deadline: impl Future<Output = ()>,
    ) -> CollectionEnd {
        tokio::pin!(deadline);
        loop {
            if self.collected.len() == self.limit.get() {
                return CollectionEnd::Full;
            }
            tokio::select! {
                biased;
                () = &mut deadline => return CollectionEnd::Deadline,
                message = receiver.recv() => match message {
                    Some(item) => self.collected.push(item),
                    None => return CollectionEnd::Closed,
                }
            }
        }
    }
    /// Transfers the accumulated items to the caller and resets the collector.
    pub fn take(&mut self) -> Vec<T> {
        std::mem::take(&mut self.collected)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::future::{Future, pending, poll_fn, ready};
    #[tokio::test(flavor = "current_thread")]
    async fn retains_partial_items_after_cancelled_collection() {
        let (sender, mut receiver) = mpsc::channel(2);
        sender.try_send(1).expect("capacity");
        let mut batch = RetainedBatchReceive::new(NonZeroUsize::new(2).expect("positive"));
        {
            let mut collect = std::pin::pin!(batch.collect(&mut receiver, pending()));
            assert!(
                poll_fn(|context| std::task::Poll::Ready(
                    collect.as_mut().poll(context).is_pending()
                ))
                .await
            );
        }
        sender.try_send(2).expect("capacity");
        assert_eq!(
            batch.collect(&mut receiver, pending()).await,
            CollectionEnd::Full
        );
        assert_eq!(batch.take(), vec![1, 2]);
    }
    #[tokio::test(flavor = "current_thread")]
    async fn ready_deadline_does_not_consume_queued_item() {
        let (sender, mut receiver) = mpsc::channel(1);
        sender.try_send(1).expect("capacity");
        let mut batch = RetainedBatchReceive::new(NonZeroUsize::MIN);
        assert_eq!(
            batch.collect(&mut receiver, ready(())).await,
            CollectionEnd::Deadline
        );
        assert_eq!(batch.take(), Vec::<u8>::new());
        assert_eq!(
            batch.collect(&mut receiver, pending()).await,
            CollectionEnd::Full
        );
        assert_eq!(batch.take(), vec![1]);
    }
    #[tokio::test(flavor = "current_thread")]
    async fn closed_input_returns_retained_tail() {
        let (sender, mut receiver) = mpsc::channel(2);
        sender.try_send(1).expect("capacity");
        drop(sender);
        let mut batch = RetainedBatchReceive::new(NonZeroUsize::new(2).expect("positive"));
        assert_eq!(
            batch.collect(&mut receiver, pending()).await,
            CollectionEnd::Closed
        );
        assert_eq!(batch.take(), vec![1]);
        assert_eq!(
            batch.collect(&mut receiver, pending()).await,
            CollectionEnd::Closed
        );
        assert_eq!(batch.take(), Vec::<u8>::new());
    }
}
