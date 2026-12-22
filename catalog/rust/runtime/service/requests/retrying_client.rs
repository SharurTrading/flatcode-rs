//! Send one request again after caller-supplied delays, counting attempts.

use std::{cell::Cell, future::Future};

use crate::retry_async::retry_async;

/// Sends a request, retrying every failure while delay futures remain.
///
/// This is the request-client framing over
/// [`retry_async`][crate::retry_async::retry_async]: unlike that
/// primitive it does not classify errors, because a client send that
/// reaches this helper is treated as retryable by the caller. Callers who
/// must stop on permanent errors should classify with `retry_async`
/// directly instead. The first send never waits, each retry consumes
/// exactly one delay future, and the send closure must be safe to run
/// again after a failure.
///
/// # Errors
/// Returns the last send error once every delay future has been used.
pub async fn send_with_retry<T, E, F, Fut, D>(
    send: F,
    delays: impl IntoIterator<Item = D>,
) -> Result<T, E>
where
    F: FnMut() -> Fut,
    Fut: Future<Output = Result<T, E>>,
    D: Future<Output = ()>,
{
    retry_async(send, |_| true, delays).await
}

/// Sends a request like [`send_with_retry`], also counting the sends.
///
/// The count includes the first send and every retry, on success and on
/// exhaustion alike, so a caller can log or meter how much retrying one
/// logical request actually cost.
///
/// # Errors
/// The result carries the last send error once every delay future has
/// been used; the count is returned in both outcomes.
pub async fn send_with_retry_counted<T, E, F, Fut, D>(
    mut send: F,
    delays: impl IntoIterator<Item = D>,
) -> (Result<T, E>, usize)
where
    F: FnMut() -> Fut,
    Fut: Future<Output = Result<T, E>>,
    D: Future<Output = ()>,
{
    let attempts = Cell::new(0_usize);
    let result = retry_async(
        || {
            attempts.set(attempts.get().saturating_add(1));
            send()
        },
        |_| true,
        delays,
    )
    .await;
    (result, attempts.get())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::future::ready;

    #[tokio::test(flavor = "current_thread")]
    async fn succeeds_on_the_third_attempt_after_two_failures() {
        let mut outcomes = [Err("down"), Err("down"), Ok(7)].into_iter();
        let result = send_with_retry(
            || ready(outcomes.next().expect("fixture has another outcome")),
            [ready(()), ready(())],
        )
        .await;
        assert_eq!(result, Ok(7));
    }

    #[tokio::test(flavor = "current_thread")]
    async fn last_error_returns_when_the_delays_run_out() {
        let mut outcomes = [Err::<(), _>(1), Err(2), Ok(())].into_iter();
        let result = send_with_retry(
            || ready(outcomes.next().expect("fixture has another outcome")),
            [ready(())],
        )
        .await;
        assert_eq!(result, Err(2));
        assert_eq!(outcomes.next(), Some(Ok(())));
    }

    #[tokio::test(flavor = "current_thread")]
    async fn first_try_success_uses_no_delay_and_counts_one_attempt() {
        let mut sends = 0_usize;
        let (result, attempts) = send_with_retry_counted(
            || {
                sends = sends.saturating_add(1);
                ready(Ok::<_, &str>("sent"))
            },
            [ready(()), ready(())],
        )
        .await;
        assert_eq!(result, Ok("sent"));
        assert_eq!(attempts, 1);
        assert_eq!(sends, 1);
    }

    #[tokio::test(flavor = "current_thread")]
    async fn counted_attempts_include_every_retry_until_success() {
        let mut outcomes = [Err("down"), Err("down"), Ok(3)].into_iter();
        let (result, attempts) = send_with_retry_counted(
            || ready(outcomes.next().expect("fixture has another outcome")),
            [ready(()), ready(()), ready(())],
        )
        .await;
        assert_eq!((result, attempts), (Ok(3), 3));
    }

    #[tokio::test(flavor = "current_thread")]
    async fn counted_attempts_stop_at_the_delay_bound_on_exhaustion() {
        let mut outcomes = [Err::<u8, _>("a"), Err("b"), Ok(1)].into_iter();
        let (result, attempts) = send_with_retry_counted(
            || ready(outcomes.next().expect("fixture has another outcome")),
            [ready(())],
        )
        .await;
        assert_eq!((result, attempts), (Err("b"), 2));
    }

    #[tokio::test(flavor = "current_thread")]
    async fn empty_delay_schedule_sends_exactly_once() {
        let mut outcomes = [Err::<u8, _>("a"), Ok(1)].into_iter();
        let (result, attempts) = send_with_retry_counted(
            || ready(outcomes.next().expect("fixture has another outcome")),
            std::iter::empty::<std::future::Ready<()>>(),
        )
        .await;
        assert_eq!((result, attempts), (Err("a"), 1));
        assert_eq!(outcomes.next(), Some(Ok(1)));
    }
}
