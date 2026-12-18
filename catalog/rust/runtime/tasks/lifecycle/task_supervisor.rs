//! Restart a fallible task on a bounded caller-defined schedule.

use std::future::Future;

use crate::{
    owned_task::OwnedTask,
    shutdown_signal::{ShutdownListener, ShutdownMode},
};
use tokio::task::JoinError;

/// Why supervised execution ended.
#[derive(Debug)]
pub enum SupervisorExit<T, E> {
    /// The operation returned a successful terminal value.
    Completed(T),
    /// The last task failed and the restart schedule was exhausted.
    Failed(E),
    /// The task panicked or was cancelled externally.
    JoinFailed(JoinError),
    /// The internal join handle was unavailable.
    MissingTask,
    /// Shutdown requested no further work.
    Shutdown(ShutdownMode),
}

/// Runs a task, restarting returned errors according to a finite delay schedule.
///
/// Successful termination, a panic or external task cancellation is terminal.
/// Drain finishes an already active task but prevents retries. Abort cancels
/// and joins an active task. A panic racing with abort remains a join failure.
/// The factory must construct repeatable,
/// cancellation-safe work; dropping the supervisor requests task cancellation.
///
/// # Panics
/// Requires an active Tokio runtime for task spawning.
pub async fn task_supervisor<T, E, F, D>(
    mut shutdown: ShutdownListener,
    mut factory: impl FnMut() -> F,
    delays: impl IntoIterator<Item = D>,
) -> SupervisorExit<T, E>
where
    T: Send + 'static,
    E: Send + 'static,
    F: Future<Output = Result<T, E>> + Send + 'static,
    D: Future<Output = ()>,
{
    let mut delays = delays.into_iter();
    loop {
        let mode = shutdown.mode();
        if mode != ShutdownMode::Running {
            return SupervisorExit::Shutdown(mode);
        }
        let mut task = OwnedTask::spawn(factory());
        let result = tokio::select! {
            biased;
            () = shutdown.wait_for_abort() => {
                return match task.abort_and_join().await {
                    Some(Err(error)) if !error.is_cancelled() => SupervisorExit::JoinFailed(error),
                    Some(_) => SupervisorExit::Shutdown(ShutdownMode::Abort),
                    None => SupervisorExit::MissingTask,
                };
            }
            result = task.join() => result,
        };
        let error = match result {
            Some(Ok(Ok(value))) => return SupervisorExit::Completed(value),
            Some(Ok(Err(error))) => error,
            Some(Err(error)) => return SupervisorExit::JoinFailed(error),
            None => return SupervisorExit::MissingTask,
        };
        let mode = shutdown.mode();
        if mode != ShutdownMode::Running {
            return SupervisorExit::Shutdown(mode);
        }
        let Some(delay) = delays.next() else {
            return SupervisorExit::Failed(error);
        };
        tokio::select! {
            biased;
            mode = shutdown.wait_for_shutdown() => return SupervisorExit::Shutdown(mode),
            () = delay => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shutdown_signal::shutdown_signal;
    use std::future::{pending, ready};

    #[tokio::test(flavor = "current_thread")]
    async fn retries_failed_task_and_returns_success() {
        let (_trigger, shutdown) = shutdown_signal();
        let mut attempts = [Err(1), Ok(2)].into_iter();
        assert!(matches!(
            task_supervisor(
                shutdown,
                || ready(attempts.next().expect("fixture has another outcome")),
                [ready(())]
            )
            .await,
            SupervisorExit::Completed(2)
        ));
    }

    #[tokio::test(flavor = "current_thread")]
    async fn reports_failure_when_retries_are_exhausted() {
        let (_trigger, shutdown) = shutdown_signal();
        assert!(matches!(
            task_supervisor(
                shutdown,
                || ready(Err::<(), _>(7)),
                std::iter::empty::<std::future::Ready<()>>()
            )
            .await,
            SupervisorExit::Failed(7)
        ));
    }

    #[tokio::test(flavor = "current_thread")]
    async fn abort_stops_running_task() {
        let (trigger, shutdown) = shutdown_signal();
        let result = task_supervisor(
            shutdown,
            || {
                trigger.abort();
                pending::<Result<(), ()>>()
            },
            [ready(())],
        )
        .await;
        assert!(matches!(
            result,
            SupervisorExit::Shutdown(ShutdownMode::Abort)
        ));
    }

    #[tokio::test(flavor = "current_thread")]
    async fn drain_stops_further_retries() {
        let (trigger, shutdown) = shutdown_signal();
        let result = task_supervisor(
            shutdown,
            || {
                trigger.drain();
                ready(Err::<(), _>("drain"))
            },
            [ready(())],
        )
        .await;
        assert!(matches!(
            result,
            SupervisorExit::Shutdown(ShutdownMode::Drain)
        ));
    }

    #[tokio::test(flavor = "current_thread")]
    async fn reports_task_panic_during_shutdown() {
        let (trigger, shutdown) = shutdown_signal();
        let result: SupervisorExit<(), ()> = task_supervisor(
            shutdown,
            || {
                let trigger = trigger.clone();
                async move {
                    trigger.abort();
                    panic!("supervised task failed during shutdown");
                }
            },
            [ready(())],
        )
        .await;
        assert!(matches!(result, SupervisorExit::JoinFailed(error) if error.is_panic()));
    }
}
