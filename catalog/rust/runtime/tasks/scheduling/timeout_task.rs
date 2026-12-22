//! Run an owned task to completion or abort it when a deadline expires.

use std::future::Future;

use tokio::task::JoinError;

use crate::owned_task::OwnedTask;

/// Final observed result of racing an owned task against a deadline.
#[derive(Debug)]
pub enum TimeoutOutcome<T> {
    /// The task finished before the deadline, or before an abort took effect.
    Completed(T),
    /// The deadline elapsed; the task was aborted and joined.
    TimedOut,
    /// The task panicked, or was cancelled by someone other than this call.
    PanickedOrCancelled(JoinError),
    /// The task had already been joined before this call observed it.
    AlreadyJoined,
}

/// Waits for an owned task, aborting and joining it if a deadline wins.
///
/// The task is consumed, so no task outlives this call: on deadline expiry
/// cancellation is requested and the abort is joined before returning.
/// Task completion takes priority when both futures are ready. A task that
/// finishes before its abort takes effect still reports
/// [`TimeoutOutcome::Completed`]. Pass a sleep future or an injected
/// deadline signal.
pub async fn with_timeout<T: Send + 'static>(
    mut task: OwnedTask<T>,
    deadline: impl Future<Output = ()>,
) -> TimeoutOutcome<T> {
    tokio::select! {
        biased;
        result = task.join() => match result {
            Some(Ok(value)) => TimeoutOutcome::Completed(value),
            Some(Err(error)) => TimeoutOutcome::PanickedOrCancelled(error),
            None => TimeoutOutcome::AlreadyJoined,
        },
        () = deadline => match task.abort_and_join().await {
            Some(Ok(value)) => TimeoutOutcome::Completed(value),
            Some(Err(error)) if error.is_panic() => TimeoutOutcome::PanickedOrCancelled(error),
            Some(Err(_)) | None => TimeoutOutcome::TimedOut,
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::sync::oneshot;

    #[tokio::test(flavor = "current_thread")]
    async fn fast_task_completes_before_pending_deadline() {
        let task = OwnedTask::spawn(std::future::ready(6));
        assert!(matches!(
            with_timeout(task, std::future::pending()).await,
            TimeoutOutcome::Completed(6)
        ));
    }

    #[tokio::test(flavor = "current_thread")]
    async fn ready_task_wins_over_ready_deadline() {
        let task = OwnedTask::spawn(std::future::ready("done"));
        tokio::task::yield_now().await;
        assert!(matches!(
            with_timeout(task, std::future::ready(())).await,
            TimeoutOutcome::Completed("done")
        ));
    }

    #[tokio::test(flavor = "current_thread")]
    async fn pending_task_times_out_and_does_not_outlive_call() {
        let (sender, receiver) = oneshot::channel::<()>();
        let task = OwnedTask::spawn(async move {
            let _sender = sender;
            std::future::pending::<()>().await;
        });
        assert!(matches!(
            with_timeout(task, std::future::ready(())).await,
            TimeoutOutcome::TimedOut
        ));
        assert!(receiver.await.is_err());
    }

    #[tokio::test(flavor = "current_thread")]
    async fn panicking_task_is_reported() {
        let task = OwnedTask::spawn(async {
            panic!("task failed");
        });
        assert!(matches!(
            with_timeout(task, std::future::pending()).await,
            TimeoutOutcome::PanickedOrCancelled(error) if error.is_panic()
        ));
    }

    #[tokio::test(flavor = "current_thread")]
    async fn externally_aborted_task_is_reported_as_cancelled() {
        let task = OwnedTask::spawn(std::future::pending::<()>());
        task.abort();
        assert!(matches!(
            with_timeout(task, std::future::pending()).await,
            TimeoutOutcome::PanickedOrCancelled(error) if error.is_cancelled()
        ));
    }

    #[tokio::test(flavor = "current_thread")]
    async fn already_joined_task_is_reported() {
        let mut task = OwnedTask::spawn(std::future::ready(1));
        assert!(matches!(task.join().await, Some(Ok(1))));
        assert!(matches!(
            with_timeout(task, std::future::pending()).await,
            TimeoutOutcome::AlreadyJoined
        ));
    }
}
