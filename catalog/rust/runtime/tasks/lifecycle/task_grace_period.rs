//! Observe task completion or abort it when a grace deadline expires.

use std::future::Future;
use tokio::task::JoinError;

use crate::owned_task::OwnedTask;

/// Final observed result after attempting a graceful shutdown.
#[derive(Debug)]
pub enum GraceOutcome<T> {
    /// Task finished before the deadline (or was already joined).
    Finished(Option<Result<T, JoinError>>),
    /// Deadline elapsed and cancellation was requested before joining.
    Deadline(Option<Result<T, JoinError>>),
}

/// Waits for an owned task, aborting and joining it if a deadline wins.
///
/// The caller signals graceful shutdown before invoking this function. Pass
/// a sleep future or injected deadline. Task completion takes priority when
/// both futures are ready. Deadline expiry requests cancellation but does not
/// guarantee the task was cancelled before finishing. Cancelling this wait
/// leaves the owned join handle intact.
pub async fn task_grace_period<T: Send + 'static>(
    task: &mut OwnedTask<T>,
    deadline: impl Future<Output = ()>,
) -> GraceOutcome<T> {
    tokio::select! {
        biased;
        result = task.join() => GraceOutcome::Finished(result),
        () = deadline => GraceOutcome::Deadline(task.abort_and_join().await),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test(flavor = "current_thread")]
    async fn completed_task_can_be_joined_without_waiting_for_deadline() {
        let mut task = OwnedTask::spawn(std::future::ready(6));
        assert!(matches!(
            task_grace_period(&mut task, std::future::pending()).await,
            GraceOutcome::Finished(Some(Ok(6)))
        ));
        assert!(matches!(
            task_grace_period(&mut task, std::future::ready(())).await,
            GraceOutcome::Finished(None)
        ));
    }

    #[tokio::test(flavor = "current_thread")]
    async fn deadline_aborts_and_joins_unfinished_task() {
        let mut task = OwnedTask::spawn(std::future::pending::<()>());
        let result = task_grace_period(&mut task, std::future::ready(())).await;
        assert!(matches!(result, GraceOutcome::Deadline(Some(Err(error))) if error.is_cancelled()));
        assert!(task.join().await.is_none());
    }
}
