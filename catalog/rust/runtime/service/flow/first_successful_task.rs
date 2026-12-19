//! Bounded parallel alternatives with first-success completion.
use std::{future::Future, num::NonZeroUsize};
use tokio::task::{JoinError, JoinSet};

/// A failed operation or task join.
#[derive(Debug)]
pub enum TaskFailure<E> {
    /// Alternative returned a domain error.
    Operation(E),
    /// Alternative panicked or was cancelled.
    Join(JoinError),
}

/// Executes up to `parallelism` independent tasks. On the first successful
/// result, aborts and joins outstanding tasks. On complete failure, returns
/// observed failures (in observed completion order). Dropping the future
/// aborts outstanding tasks, so all alternatives must tolerate cancellation.
/// # Errors
/// Returns all failures when no alternative succeeds, including an empty
/// failure list when there were no alternatives.
/// # Panics
/// Requires an active Tokio runtime to spawn alternatives.
pub async fn first_successful_task<I, T, E, F>(
    inputs: I,
    parallelism: NonZeroUsize,
    mut map: impl FnMut(I::Item) -> F,
) -> Result<T, Vec<TaskFailure<E>>>
where
    I: IntoIterator,
    T: Send + 'static,
    E: Send + 'static,
    F: Future<Output = Result<T, E>> + Send + 'static,
{
    let mut inputs = inputs.into_iter().fuse();
    let mut tasks = JoinSet::new();
    let mut failures = Vec::new();
    loop {
        while tasks.len() < parallelism.get() {
            let Some(input) = inputs.next() else {
                break;
            };
            tasks.spawn(map(input));
        }
        match tasks.join_next().await {
            Some(Ok(Ok(value))) => {
                tasks.shutdown().await;
                return Ok(value);
            }
            Some(Ok(Err(error))) => failures.push(TaskFailure::Operation(error)),
            Some(Err(error)) => failures.push(TaskFailure::Join(error)),
            None => return Err(failures),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::future::{pending, ready};
    use tokio::sync::oneshot;
    #[tokio::test(flavor = "current_thread")]
    async fn failed_alternative_leaves_later_alternative_eligible() {
        let result = first_successful_task([Err("failed"), Ok(7)], NonZeroUsize::MIN, ready).await;
        assert_eq!(result.expect("second succeeds"), 7);
    }
    #[tokio::test(flavor = "current_thread")]
    async fn successful_task_aborts_unfinished_alternative_before_return() {
        let (started, observed) = oneshot::channel();
        let (release, blocked) = oneshot::channel::<()>();
        let tasks = [
            Box::pin(async move {
                started.send(()).expect("observer");
                blocked.await.expect("not released");
                Err::<u8, ()>(())
            }) as std::pin::Pin<Box<dyn Future<Output = Result<u8, ()>> + Send>>,
            Box::pin(async move {
                observed.await.expect("loser started");
                Ok(7)
            }),
        ];
        let result = first_successful_task(
            tasks,
            NonZeroUsize::new(2).expect("positive"),
            std::convert::identity,
        )
        .await;
        assert_eq!(result.expect("winner"), 7);
        assert!(release.is_closed());
    }
    #[tokio::test(flavor = "current_thread")]
    async fn returns_all_failures_and_empty_input_is_explicit_failure() {
        let failed = first_successful_task([1, 2], NonZeroUsize::MIN, |value| {
            ready(Err::<u8, _>(value))
        })
        .await
        .expect_err("all fail");
        assert!(matches!(
            failed.as_slice(),
            [TaskFailure::Operation(1), TaskFailure::Operation(2)]
        ));
        let empty =
            first_successful_task::<_, u8, (), _>(Vec::<u8>::new(), NonZeroUsize::MIN, |_| {
                pending()
            })
            .await
            .expect_err("empty");
        assert_eq!(empty.len(), 0);
    }
    #[tokio::test(flavor = "current_thread")]
    async fn first_success_at_single_slot_never_starts_later_inputs() {
        let mut started = Vec::new();
        let result = first_successful_task([1, 2, 3], NonZeroUsize::MIN, |input| {
            started.push(input);
            ready(Ok::<_, ()>(input))
        })
        .await;
        assert_eq!(result.expect("first succeeds"), 1);
        assert_eq!(started, vec![1]);
    }

    #[tokio::test(flavor = "current_thread")]
    async fn panicked_alternative_is_reported_as_join_error() {
        let failure = first_successful_task::<_, u8, (), _>([()], NonZeroUsize::MIN, |()| async {
            panic!("alternative panics")
        })
        .await
        .expect_err("no successful alternative");
        assert!(matches!(failure.as_slice(),[TaskFailure::Join(error)] if error.is_panic()));
    }
}
