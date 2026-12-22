//! Send on a bounded channel before a deadline, recovering the item.

use std::future::Future;

use tokio::sync::mpsc;

/// A send that did not happen, with the item returned to the caller.
#[derive(Debug, PartialEq, Eq)]
pub enum SendBeforeDeadlineError<T> {
    /// The deadline elapsed before channel capacity was reserved.
    TimedOut(T),
    /// All receivers were dropped before capacity could be reserved.
    Closed(T),
}

/// Sends `item` if channel capacity is reserved before `deadline` elapses.
///
/// Capacity is reserved with [`mpsc::Sender::reserve`], so the item is only
/// consumed once the send cannot fail; on timeout or closure the item comes
/// back in the error. A ready deadline wins over simultaneously available
/// capacity. Dropping this future before reservation drops the item without
/// enqueueing it.
///
/// # Errors
/// Returns the item on deadline expiry or when all receivers are gone.
pub async fn send_before_deadline<T>(
    sender: &mpsc::Sender<T>,
    item: T,
    deadline: impl Future<Output = ()>,
) -> Result<(), SendBeforeDeadlineError<T>> {
    tokio::select! {
        biased;
        () = deadline => Err(SendBeforeDeadlineError::TimedOut(item)),
        permit = sender.reserve() => match permit {
            Ok(permit) => {
                permit.send(item);
                Ok(())
            }
            Err(_) => Err(SendBeforeDeadlineError::Closed(item)),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::future::{pending, ready};

    #[tokio::test(flavor = "current_thread")]
    async fn sends_when_capacity_is_available() {
        let (sender, mut receiver) = mpsc::channel(1);
        assert_eq!(send_before_deadline(&sender, 7, pending()).await, Ok(()));
        assert_eq!(receiver.recv().await, Some(7));
    }

    #[tokio::test(flavor = "current_thread")]
    async fn full_channel_and_ready_deadline_returns_item() {
        let (sender, mut receiver) = mpsc::channel(1);
        sender.send(1).await.expect("channel has capacity");
        assert_eq!(
            send_before_deadline(&sender, 2, ready(())).await,
            Err(SendBeforeDeadlineError::TimedOut(2))
        );
        assert_eq!(receiver.recv().await, Some(1));
        assert!(receiver.try_recv().is_err());
    }

    #[tokio::test(flavor = "current_thread")]
    async fn dropped_receiver_returns_item_as_closed() {
        let (sender, receiver) = mpsc::channel::<&str>(1);
        drop(receiver);
        assert_eq!(
            send_before_deadline(&sender, "lost", pending()).await,
            Err(SendBeforeDeadlineError::Closed("lost"))
        );
    }

    #[tokio::test(flavor = "current_thread")]
    async fn ready_deadline_wins_over_available_capacity() {
        let (sender, mut receiver) = mpsc::channel(1);
        assert_eq!(
            send_before_deadline(&sender, 3, ready(())).await,
            Err(SendBeforeDeadlineError::TimedOut(3))
        );
        assert!(receiver.try_recv().is_err());
    }

    #[tokio::test(flavor = "current_thread")]
    async fn send_completes_when_receiver_frees_capacity_before_deadline() {
        let (sender, mut receiver) = mpsc::channel(1);
        sender.send(1).await.expect("channel has capacity");
        let mut sending = std::pin::pin!(send_before_deadline(&sender, 2, pending()));
        assert!(
            std::future::poll_fn(|cx| std::task::Poll::Ready(
                sending.as_mut().poll(cx).is_pending()
            ))
            .await
        );
        assert_eq!(receiver.recv().await, Some(1));
        assert_eq!(sending.await, Ok(()));
        assert_eq!(receiver.recv().await, Some(2));
    }

    #[tokio::test(flavor = "current_thread")]
    async fn receiver_dropped_while_waiting_returns_item_as_closed() {
        let (sender, receiver) = mpsc::channel(1);
        sender.send(1).await.expect("channel has capacity");
        let mut sending = std::pin::pin!(send_before_deadline(&sender, 2, pending()));
        assert!(
            std::future::poll_fn(|cx| std::task::Poll::Ready(
                sending.as_mut().poll(cx).is_pending()
            ))
            .await
        );
        drop(receiver);
        assert_eq!(sending.await, Err(SendBeforeDeadlineError::Closed(2)));
    }
}
