//! One deadline covering both bounded admission and a correlated response.

use std::future::Future;

use crate::{request_client::RequestClient, request_reply::request_reply};

/// Failure before or after a request entered its service queue.
#[derive(Debug, PartialEq, Eq)]
pub enum CallError<T> {
    /// Deadline elapsed before admission; the input remains unprocessed.
    AdmissionDeadline(T),
    /// The service closed before admitting the input.
    Closed(T),
    /// Deadline elapsed after admission; execution may still happen.
    ResponseDeadline,
    /// The request was admitted but its response route was dropped.
    ResponseLost,
}

/// Waits for a queue slot, submits once, and waits for a reply using one deadline.
///
/// A ready deadline wins both admission and response races. Dropping the
/// future before admission drops the input without enqueueing it. After
/// admission neither timeout nor cancellation guarantees that the service
/// operation was cancelled. Pass a timer or another deadline signal.
///
/// # Errors
/// Returns typed admission, response or deadline failures.
pub async fn request_with_deadline<T, R>(
    client: &RequestClient<T, R>,
    input: T,
    deadline: impl Future<Output = ()>,
) -> Result<R, CallError<T>> {
    tokio::pin!(deadline);
    let permit = tokio::select! {
        biased;
        () = &mut deadline => return Err(CallError::AdmissionDeadline(input)),
        permit = client.reserve() => match permit {
            Ok(permit) => permit,
            Err(_) => return Err(CallError::Closed(input)),
        }
    };
    let (request, response) = request_reply(input);
    permit.send(request);
    tokio::select! {
        biased;
        () = &mut deadline => Err(CallError::ResponseDeadline),
        result = response => result.map_err(|_| CallError::ResponseLost),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{mailbox_capacity::MailboxCapacity, request_client::request_channel};
    use std::future::{pending, ready};

    #[tokio::test(flavor = "current_thread")]
    async fn expired_deadline_before_admission_preserves_input() {
        let (client, requests) =
            request_channel::<_, u32>(MailboxCapacity::new(1).expect("valid mailbox capacity"));
        assert_eq!(
            request_with_deadline(&client, "too late", ready(())).await,
            Err(CallError::AdmissionDeadline("too late"))
        );
        assert!(requests.is_empty());
    }

    #[tokio::test(flavor = "current_thread")]
    async fn response_deadline_abandons_admitted_request() {
        let (client, mut requests) =
            request_channel::<_, u32>(MailboxCapacity::new(1).expect("positive mailbox capacity"));
        let (release, deadline) = tokio::sync::oneshot::channel();
        let mut call = std::pin::pin!(request_with_deadline(&client, "admitted", async {
            deadline.await.expect("test releases deadline signal");
        }));
        assert!(
            std::future::poll_fn(|cx| std::task::Poll::Ready(call.as_mut().poll(cx).is_pending()))
                .await
        );
        let request = requests.recv().await.expect("expected queued message");
        release.send(()).expect("receiver is still active");
        assert_eq!(call.await, Err(CallError::ResponseDeadline));
        assert!(request.is_abandoned());
        assert_eq!(request.into_input(), "admitted");
    }

    #[tokio::test(flavor = "current_thread")]
    async fn response_before_deadline_is_delivered() {
        let (client, mut requests) =
            request_channel::<_, u32>(MailboxCapacity::new(1).expect("positive mailbox capacity"));
        let (response, ()) =
            tokio::join!(request_with_deadline(&client, "reply", pending()), async {
                let (input, sender) = requests
                    .recv()
                    .await
                    .expect("expected queued message")
                    .into_parts();
                assert_eq!(input, "reply");
                sender.send(7).expect("receiver is still active");
            });
        assert_eq!(response, Ok(7));
    }

    #[tokio::test(flavor = "current_thread")]
    async fn closed_mailbox_preserves_unadmitted_input() {
        let (client, mut requests) =
            request_channel::<_, u32>(MailboxCapacity::new(1).expect("positive mailbox capacity"));
        requests.close();
        assert_eq!(
            request_with_deadline(&client, "closed", pending()).await,
            Err(CallError::Closed("closed"))
        );
    }
}
