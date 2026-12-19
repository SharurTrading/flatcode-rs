//! Preserve caller ownership until async queue admission succeeds.
use std::future::Future;
use tokio::sync::mpsc;

/// Result of attempting admission.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SendOutcome {
    /// No input was pending.
    Empty,
    /// The input entered the queue.
    Queued,
    /// Deadline completed before admission.
    Deadline,
    /// Receiver closed before admission.
    Closed,
}

/// Queues a pending item only after reserving capacity. A ready deadline wins
/// over reservation. Dropping the future before admission leaves the pending
/// item untouched; no suspension occurs between reservation and sending.
pub async fn send_pending_item<T>(
    sender: &mpsc::Sender<T>,
    pending: &mut Option<T>,
    deadline: impl Future<Output = ()>,
) -> SendOutcome {
    if pending.is_none() {
        return SendOutcome::Empty;
    }
    let permit = tokio::select! {
        biased;
        () = deadline => return SendOutcome::Deadline,
        permit = sender.reserve() => match permit {
            Ok(permit) => permit,
            Err(_) => return SendOutcome::Closed,
        },
    };
    let Some(item) = pending.take() else {
        return SendOutcome::Empty;
    };
    permit.send(item);
    SendOutcome::Queued
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::future::{Future, pending, poll_fn, ready};
    #[tokio::test(flavor = "current_thread")]
    async fn cancelled_admission_retains_pending_item_for_retry() {
        let (sender, mut receiver) = mpsc::channel(1);
        sender.try_send("first").expect("capacity");
        let mut item = Some("second");
        {
            let mut sending = std::pin::pin!(send_pending_item(&sender, &mut item, pending()));
            assert!(
                poll_fn(|context| std::task::Poll::Ready(
                    sending.as_mut().poll(context).is_pending()
                ))
                .await
            );
        }
        assert_eq!(item, Some("second"));
        assert_eq!(receiver.recv().await, Some("first"));
        assert_eq!(
            send_pending_item(&sender, &mut item, pending()).await,
            SendOutcome::Queued
        );
        assert_eq!(item, None);
        assert_eq!(receiver.recv().await, Some("second"));
    }
    #[tokio::test(flavor = "current_thread")]
    async fn empty_pending_and_ready_deadline_do_not_send() {
        let (sender, mut receiver) = mpsc::channel(1);
        let mut item = None;
        assert_eq!(
            send_pending_item(&sender, &mut item, pending()).await,
            SendOutcome::Empty
        );
        item = Some("item");
        assert_eq!(
            send_pending_item(&sender, &mut item, ready(())).await,
            SendOutcome::Deadline
        );
        assert_eq!(item, Some("item"));
        assert!(receiver.try_recv().is_err());
    }
    #[tokio::test(flavor = "current_thread")]
    async fn closed_receiver_preserves_pending_item() {
        let (sender, receiver) = mpsc::channel(1);
        drop(receiver);
        let mut item = Some("item");
        assert_eq!(
            send_pending_item(&sender, &mut item, pending()).await,
            SendOutcome::Closed
        );
        assert_eq!(item, Some("item"));
    }
}
