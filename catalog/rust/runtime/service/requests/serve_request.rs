//! Execute accepted requests and return their correlated responses.

use std::future::Future;

use crate::request_reply::Request;

/// Whether a completed response reached its waiting receiver.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Delivery {
    /// The response was successfully handed to its receiver.
    Delivered,
    /// The caller dropped its response route.
    Abandoned,
}

/// Runs every admitted request to completion, even if its caller leaves.
///
/// Dropping this future cancels the operation. Use it when abandoning the
/// response is distinct from cancelling a committed operation.
pub async fn serve_request<T, R, F>(
    request: Request<T, R>,
    operation: impl FnOnce(T) -> F,
) -> Delivery
where
    F: Future<Output = R>,
{
    let (input, reply) = request.into_parts();
    let result = operation(input).await;
    match reply.send(result) {
        Ok(()) => Delivery::Delivered,
        Err(_) => Delivery::Abandoned,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::request_reply::request_reply;

    #[tokio::test(flavor = "current_thread")]
    async fn delivers_handler_result_to_waiting_caller() {
        let (request, response) = request_reply(3_u32);
        assert_eq!(
            serve_request(request, |n| async move { n.saturating_mul(2) }).await,
            Delivery::Delivered
        );
        assert_eq!(response.await.expect("handler sends response"), 6);
    }

    #[tokio::test(flavor = "current_thread")]
    async fn abandoned_caller_does_not_skip_handler() {
        let (request, response) = request_reply(());
        drop(response);
        let completed = std::cell::Cell::new(false);
        assert_eq!(
            serve_request(request, |()| async { completed.set(true) }).await,
            Delivery::Abandoned
        );
        assert!(completed.get());
    }
}
