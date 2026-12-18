//! Bounded request submission with input recovery on rejected admission.

use tokio::sync::{mpsc, oneshot};

use crate::{
    mailbox_capacity::MailboxCapacity,
    request_reply::{Request, request_reply},
};

/// Reasons a nonblocking submission could not enter the queue.
#[derive(Debug, PartialEq, Eq)]
pub enum Rejected<T> {
    /// All queue slots are occupied.
    Full(T),
    /// The service has closed its input.
    Closed(T),
}

/// A cloneable client for one bounded request queue.
#[derive(Debug)]
pub struct RequestClient<T, R> {
    sender: mpsc::Sender<Request<T, R>>,
}

impl<T, R> Clone for RequestClient<T, R> {
    fn clone(&self) -> Self {
        Self {
            sender: self.sender.clone(),
        }
    }
}

impl<T, R> RequestClient<T, R> {
    /// Submits immediately or returns the original input.
    ///
    /// # Errors
    /// Returns the input if the queue is full or closed.
    pub fn try_submit(&self, input: T) -> Result<oneshot::Receiver<R>, Rejected<T>> {
        let permit = match self.sender.try_reserve() {
            Ok(permit) => permit,
            Err(mpsc::error::TrySendError::Full(())) => return Err(Rejected::Full(input)),
            Err(mpsc::error::TrySendError::Closed(())) => return Err(Rejected::Closed(input)),
        };
        let (request, response) = request_reply(input);
        permit.send(request);
        Ok(response)
    }

    /// Reserves admission before taking ownership of an input.
    ///
    /// Cancelling the wait releases its place in the bounded queue.
    ///
    /// # Errors
    /// Returns an error if the queue closes before admission.
    pub async fn reserve(
        &self,
    ) -> Result<mpsc::Permit<'_, Request<T, R>>, mpsc::error::SendError<()>> {
        self.sender.reserve().await
    }

    /// Waits for a queue slot and then submits.
    ///
    /// Cancelling this future before admission drops the input without enqueueing it.
    ///
    /// # Errors
    /// Returns the original input if the queue closes before admission.
    pub async fn submit(&self, input: T) -> Result<oneshot::Receiver<R>, T> {
        let Ok(permit) = self.reserve().await else {
            return Err(input);
        };
        let (request, response) = request_reply(input);
        permit.send(request);
        Ok(response)
    }
}

/// Creates a bounded service queue and its request client.
#[must_use]
pub fn request_channel<T, R>(
    capacity: MailboxCapacity,
) -> (RequestClient<T, R>, mpsc::Receiver<Request<T, R>>) {
    let (sender, receiver) = mpsc::channel(capacity.get());
    (RequestClient { sender }, receiver)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test(flavor = "current_thread")]
    async fn waits_for_mailbox_space_and_drains_existing_requests_after_close() {
        let (client, mut requests) =
            request_channel::<_, u32>(MailboxCapacity::new(1).expect("valid mailbox capacity"));
        let first = client.try_submit("first").expect("mailbox has space");
        assert!(matches!(
            client.try_submit("second"),
            Err(Rejected::Full("second"))
        ));

        let waiting = client.submit("second");
        tokio::pin!(waiting);
        assert!(
            std::future::poll_fn(|cx| std::task::Poll::Ready(
                waiting.as_mut().poll(cx).is_pending()
            ))
            .await
        );
        let (first_input, first_sender) = requests
            .recv()
            .await
            .expect("expected queued message")
            .into_parts();
        assert_eq!(first_input, "first");
        first_sender.send(1).expect("receiver is still active");
        let second = waiting.await.expect("mailbox admits waiting request");
        requests.close();
        assert!(matches!(
            client.try_submit("third"),
            Err(Rejected::Closed("third"))
        ));
        assert!(matches!(client.submit("fourth").await, Err("fourth")));
        let (second_input, second_sender) = requests
            .recv()
            .await
            .expect("expected queued message")
            .into_parts();
        assert_eq!(second_input, "second");
        second_sender.send(2).expect("receiver is still active");
        assert!(requests.recv().await.is_none());
        assert_eq!(second.await.expect("second request receives its reply"), 2);
        assert_eq!(first.await.expect("first request receives its reply"), 1);
    }
}
