//! Owned request envelopes with a unique response channel.

use tokio::sync::oneshot;

/// A request paired with its only response route.
#[derive(Debug)]
pub struct Request<T, R> {
    input: T,
    reply: oneshot::Sender<R>,
}

impl<T, R> Request<T, R> {
    /// Separates the input from the response route.
    #[must_use]
    pub fn into_parts(self) -> (T, oneshot::Sender<R>) {
        (self.input, self.reply)
    }

    /// Recovers the unprocessed input and closes the response route.
    #[must_use]
    pub fn into_input(self) -> T {
        self.input
    }

    /// Returns whether the response recipient has left.
    #[must_use]
    pub fn is_abandoned(&self) -> bool {
        self.reply.is_closed()
    }
}

/// Pairs an input with a fresh, independently correlated response receiver.
pub fn request_reply<T, R>(input: T) -> (Request<T, R>, oneshot::Receiver<R>) {
    let (reply, receiver) = oneshot::channel();
    (Request { input, reply }, receiver)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test(flavor = "current_thread")]
    async fn out_of_order_responses_reach_corresponding_callers() {
        let (first, first_reply) = request_reply::<_, u32>("first");
        let (second, second_reply) = request_reply::<_, u32>("second");
        let (input, reply) = second.into_parts();
        assert_eq!(input, "second");
        reply.send(2).expect("receiver is still active");
        let (input, reply) = first.into_parts();
        assert_eq!(input, "first");
        reply.send(1).expect("receiver is still active");
        assert_eq!(first_reply.await.expect("first response is delivered"), 1);
        assert_eq!(second_reply.await.expect("second response is delivered"), 2);
    }

    #[tokio::test(flavor = "current_thread")]
    async fn dropped_receiver_marks_request_abandoned_and_preserves_input() {
        let (request, receiver) = request_reply::<_, ()>(String::from("retry"));
        drop(receiver);
        assert!(request.is_abandoned());
        assert_eq!(request.into_input(), "retry");
    }

    #[tokio::test(flavor = "current_thread")]
    async fn dropping_request_closes_response_channel() {
        let (request, receiver) = request_reply::<_, ()>(());
        drop(request);
        assert!(receiver.await.is_err());
    }
}
