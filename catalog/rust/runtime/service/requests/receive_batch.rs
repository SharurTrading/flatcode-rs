//! Bounded accumulation until a deadline, a closed input or a full batch.

use std::{future::Future, num::NonZeroUsize};

use tokio::sync::mpsc;

/// The condition that finished batch collection.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BatchEnd {
    /// The requested batch size was reached.
    Full,
    /// The input closed and no further messages remain.
    Closed,
    /// The supplied deadline future completed.
    Deadline,
}

/// A batch in queue order and the reason it is ready.
#[derive(Debug, PartialEq, Eq)]
pub struct Batch<T> {
    /// Messages collected before the stopping condition.
    pub items: Vec<T>,
    /// The stopping condition.
    pub end: BatchEnd,
}

/// Receives until the count limit, deadline or drained input.
///
/// Pass a timer future such as `tokio::time::sleep(duration)` for a time
/// bound, or another future for a deterministic deadline signal. A ready
/// deadline takes priority over receiving more messages. Run the future to
/// completion: dropping it discards messages already collected.
pub async fn receive_batch<T>(
    receiver: &mut mpsc::Receiver<T>,
    limit: NonZeroUsize,
    deadline: impl Future<Output = ()>,
) -> Batch<T> {
    tokio::pin!(deadline);
    let mut items = Vec::new();
    let end = loop {
        if items.len() == limit.get() {
            break BatchEnd::Full;
        }
        tokio::select! {
            biased;
            () = &mut deadline => break BatchEnd::Deadline,
            message = receiver.recv() => match message {
                Some(item) => items.push(item),
                None => break BatchEnd::Closed,
            }
        }
    };
    Batch { items, end }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::future::{pending, ready};

    #[tokio::test(flavor = "current_thread")]
    async fn stops_at_batch_limit_or_deadline_and_drains_when_closed() {
        let (sender, mut receiver) = mpsc::channel(4);
        for message in 1..=3 {
            sender.try_send(message).expect("mailbox has space");
        }
        let limit = NonZeroUsize::new(2).expect("nonzero test input");
        assert_eq!(
            receive_batch(&mut receiver, limit, pending()).await,
            Batch {
                items: vec![1, 2],
                end: BatchEnd::Full
            }
        );
        assert_eq!(
            receive_batch(&mut receiver, limit, ready(())).await,
            Batch {
                items: vec![],
                end: BatchEnd::Deadline
            }
        );
        drop(sender);
        assert_eq!(
            receive_batch(&mut receiver, limit, pending()).await,
            Batch {
                items: vec![3],
                end: BatchEnd::Closed
            }
        );
        assert_eq!(
            receive_batch(&mut receiver, limit, pending()).await,
            Batch {
                items: vec![],
                end: BatchEnd::Closed
            }
        );
    }

    #[tokio::test(flavor = "current_thread")]
    async fn deadline_returns_partial_batch() {
        let limit = NonZeroUsize::new(2).expect("positive batch size");
        let (sender, mut receiver) = mpsc::channel(2);
        sender.try_send(7).expect("mailbox has space");
        let (deadline, signal) = tokio::sync::oneshot::channel();
        let mut batch = std::pin::pin!(receive_batch(&mut receiver, limit, async {
            signal.await.expect("test releases deadline signal");
        }));
        assert!(
            std::future::poll_fn(|cx| std::task::Poll::Ready(batch.as_mut().poll(cx).is_pending()))
                .await
        );
        deadline.send(()).expect("receiver is still active");
        assert_eq!(
            batch.await,
            Batch {
                items: vec![7],
                end: BatchEnd::Deadline
            }
        );
    }
}
