//! Cancel work whose only response recipient has departed.

use std::future::Future;

use crate::{request_reply::Request, serve_request::Delivery};

/// Runs a cancellation-safe operation only while the caller still wants its result.
///
/// Previously abandoned requests are skipped without constructing the operation.
/// When cancellation and completion are both observable, cancellation wins.
/// Dropping a future cannot undo side effects that already happened.
pub async fn cancel_abandoned<T, R, F>(
    request: Request<T, R>,
    operation: impl FnOnce(T) -> F,
) -> Delivery
where
    F: Future<Output = R>,
{
    let (input, mut reply) = request.into_parts();
    if reply.is_closed() {
        return Delivery::Abandoned;
    }
    tokio::select! {
        biased;
        () = reply.closed() => Delivery::Abandoned,
        result = operation(input) => match reply.send(result) {
            Ok(()) => Delivery::Delivered,
            Err(_) => Delivery::Abandoned,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::request_reply::request_reply;

    #[tokio::test(flavor = "current_thread")]
    async fn abandoned_request_never_invokes_handler() {
        let (request, response) = request_reply(());
        drop(response);
        let invoked = std::cell::Cell::new(false);
        assert_eq!(
            cancel_abandoned(request, |()| {
                invoked.set(true);
                std::future::ready(1)
            })
            .await,
            Delivery::Abandoned
        );
        assert!(!invoked.get());
    }

    #[tokio::test(flavor = "current_thread")]
    async fn live_request_receives_reply() {
        let (request, response) = request_reply(2);
        assert_eq!(
            cancel_abandoned(request, |n| async move { n }).await,
            Delivery::Delivered
        );
        assert_eq!(response.await.expect("handler sends response"), 2);
    }

    #[tokio::test(flavor = "current_thread")]
    async fn dropping_response_cancels_running_handler() {
        let (request, response) = request_reply::<_, ()>(());
        let (started, signal) = tokio::sync::oneshot::channel();
        let worker = tokio::spawn(cancel_abandoned(request, |()| async move {
            started.send(()).expect("receiver is still active");
            std::future::pending::<()>().await;
        }));
        signal.await.expect("handler signals it has started");
        drop(response);
        assert_eq!(
            worker.await.expect("cancelled handler returns normally"),
            Delivery::Abandoned
        );
    }
}
