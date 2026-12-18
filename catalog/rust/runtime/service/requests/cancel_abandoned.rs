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
    async fn contract() {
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

        let (request, response) = request_reply(2);
        assert_eq!(
            cancel_abandoned(request, |n| async move { n }).await,
            Delivery::Delivered
        );
        assert_eq!(response.await.unwrap(), 2);

        let (request, response) = request_reply::<_, ()>(());
        let (started, signal) = tokio::sync::oneshot::channel();
        let worker = tokio::spawn(cancel_abandoned(request, |()| async move {
            started.send(()).unwrap();
            std::future::pending::<()>().await;
        }));
        signal.await.unwrap();
        drop(response);
        assert_eq!(worker.await.unwrap(), Delivery::Abandoned);
    }
}
