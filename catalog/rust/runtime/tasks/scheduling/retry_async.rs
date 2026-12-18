//! Asynchronous retries with caller-supplied delay futures and error classification.

use std::future::Future;

/// Runs an operation and retries only classified errors within the supplied schedule.
///
/// Each retry consumes exactly one delay future. The initial attempt never
/// waits. Success, a terminal error or exhausting the schedule ends the loop.
/// The schedule must be finite for a finite retry bound and the caller must
/// ensure operations can be safely repeated and cancelled.
///
/// # Errors
/// Returns the last operation error when no further retry is authorized.
pub async fn retry_async<T, E, F, D>(
    mut operation: impl FnMut() -> F,
    mut can_retry: impl FnMut(&E) -> bool,
    delays: impl IntoIterator<Item = D>,
) -> Result<T, E>
where
    F: Future<Output = Result<T, E>>,
    D: Future<Output = ()>,
{
    let mut delays = delays.into_iter();
    loop {
        match operation().await {
            Err(error) if can_retry(&error) => {
                let Some(delay) = delays.next() else {
                    return Err(error);
                };
                delay.await;
            }
            result => return result,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::future::ready;

    #[tokio::test(flavor = "current_thread")]
    async fn retries_transient_failures_until_success() {
        let mut outcomes = [Err("transient"), Err("transient"), Ok(5)].into_iter();
        let result = retry_async(
            || ready(outcomes.next().expect("fixture has another outcome")),
            |error| *error == "transient",
            [ready(()), ready(())],
        )
        .await;
        assert_eq!(result, Ok(5));
    }

    #[tokio::test(flavor = "current_thread")]
    async fn terminal_failure_stops_retrying() {
        let mut outcomes = [Err::<u8, _>("transient"), Err("terminal"), Ok(5)].into_iter();
        let result = retry_async(
            || ready(outcomes.next().expect("fixture has another outcome")),
            |error| *error == "transient",
            [ready(()), ready(())],
        )
        .await;
        assert_eq!(result, Err("terminal"));
        assert_eq!(outcomes.next(), Some(Ok(5)));
    }

    #[tokio::test(flavor = "current_thread")]
    async fn last_failure_is_returned_after_retry_delays_are_exhausted() {
        let mut outcomes = [Err::<(), _>(1), Err(2)].into_iter();
        assert_eq!(
            retry_async(
                || ready(outcomes.next().expect("fixture has another outcome")),
                |_| true,
                [ready(())]
            )
            .await,
            Err(2)
        );
    }
}
