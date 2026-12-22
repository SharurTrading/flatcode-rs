//! Run one service future as an owned task with a graceful shutdown.
//!
//! The service runs until it finishes on its own or shutdown is
//! requested. A shutdown request starts a caller-supplied grace period;
//! escalating to abort ends that grace early.

use std::future::Future;

use tokio::task::JoinError;

use crate::owned_task::OwnedTask;
use crate::shutdown_signal::ShutdownListener;
use crate::task_grace_period::{GraceOutcome, task_grace_period};

/// How a graceful service run ended.
#[derive(Debug)]
pub enum ServiceExit<T> {
    /// The service finished before any shutdown request was observed.
    ///
    /// Holds the join outcome exactly as [`OwnedTask::join`] reports it.
    Completed(Option<Result<T, JoinError>>),
    /// Shutdown was requested and the grace period decided the ending.
    ///
    /// [`GraceOutcome::Finished`] means the service completed inside the
    /// grace period; [`GraceOutcome::Deadline`] means the grace expired
    /// (or abort cut it short) and cancellation was requested.
    Shutdown(GraceOutcome<T>),
}

/// Spawns `main` as an owned task and supervises its shutdown.
///
/// The listener is used in two exact steps. First,
/// [`ShutdownListener::wait_for_shutdown`] races the task: it resolves on
/// drain, on abort, and when every trigger is dropped (which the signal
/// reports as abort). Task completion is biased first, so a service that
/// finishes at the same moment as a shutdown request reports
/// [`ServiceExit::Completed`]. Second, once shutdown wins, `make_grace`
/// is called once and its future becomes the deadline of
/// [`task_grace_period`], raced against
/// [`ShutdownListener::wait_for_abort`]: escalating to abort during the
/// grace period ends the grace at once instead of waiting it out, and an
/// abort that was already requested gives the service no grace at all.
/// `make_grace` is never called when the service completes first.
///
/// The service future itself is responsible for reacting to drain (for
/// example through its own listener clone); this function only bounds
/// how long it may take. Deadline expiry requests cancellation but does
/// not guarantee the task had not already finished.
///
/// # Panics
/// Requires an active Tokio runtime.
pub async fn graceful_service<T, D>(
    main: impl Future<Output = T> + Send + 'static,
    mut listener: ShutdownListener,
    make_grace: impl FnOnce() -> D,
) -> ServiceExit<T>
where
    T: Send + 'static,
    D: Future<Output = ()>,
{
    let mut task = OwnedTask::spawn(main);
    tokio::select! {
        biased;
        result = task.join() => ServiceExit::Completed(result),
        _shutdown_mode = listener.wait_for_shutdown() => {
            let grace = make_grace();
            tokio::pin!(grace);
            let deadline = async {
                tokio::select! {
                    biased;
                    () = &mut grace => {}
                    () = listener.wait_for_abort() => {}
                }
            };
            ServiceExit::Shutdown(task_grace_period(&mut task, deadline).await)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shutdown_signal::shutdown_signal;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering};
    use tokio::sync::oneshot;

    #[tokio::test(flavor = "current_thread")]
    async fn service_completing_before_shutdown_reports_completed() {
        let (_trigger, listener) = shutdown_signal();
        let exit = graceful_service(std::future::ready(42), listener, std::future::pending).await;
        assert!(matches!(exit, ServiceExit::Completed(Some(Ok(42)))));
    }

    #[tokio::test(flavor = "current_thread")]
    async fn grace_factory_is_not_called_when_the_service_completes_first() {
        let (_trigger, listener) = shutdown_signal();
        let called = Arc::new(AtomicBool::new(false));
        let flag = Arc::clone(&called);
        let exit = graceful_service(std::future::ready("done"), listener, move || {
            flag.store(true, Ordering::SeqCst);
            std::future::pending()
        })
        .await;
        assert!(matches!(exit, ServiceExit::Completed(Some(Ok("done")))));
        assert!(!called.load(Ordering::SeqCst));
    }

    #[tokio::test(flavor = "current_thread")]
    async fn drain_lets_the_service_finish_within_the_grace_period() {
        let (trigger, listener) = shutdown_signal();
        let (release, held) = oneshot::channel::<i32>();
        let service = tokio::spawn(graceful_service(
            async move { held.await.unwrap_or(-1) },
            listener,
            std::future::pending,
        ));
        tokio::task::yield_now().await;
        trigger.drain();
        release.send(7).expect("service is waiting");
        let exit = service.await.expect("service task finishes");
        assert!(matches!(
            exit,
            ServiceExit::Shutdown(GraceOutcome::Finished(Some(Ok(7))))
        ));
    }

    #[tokio::test(flavor = "current_thread")]
    async fn grace_expiry_aborts_an_unfinished_service() {
        let (trigger, listener) = shutdown_signal();
        trigger.drain();
        let exit = graceful_service(std::future::pending::<()>(), listener, || {
            std::future::ready(())
        })
        .await;
        assert!(matches!(
            exit,
            ServiceExit::Shutdown(GraceOutcome::Deadline(Some(Err(error))))
            if error.is_cancelled()
        ));
    }

    #[tokio::test(flavor = "current_thread")]
    async fn abort_during_the_grace_period_ends_the_grace_early() {
        let (trigger, listener) = shutdown_signal();
        let service = tokio::spawn(graceful_service(
            std::future::pending::<()>(),
            listener,
            std::future::pending,
        ));
        tokio::task::yield_now().await;
        trigger.drain();
        tokio::task::yield_now().await;
        assert!(!service.is_finished());
        trigger.abort();
        let exit = service.await.expect("service task finishes");
        assert!(matches!(
            exit,
            ServiceExit::Shutdown(GraceOutcome::Deadline(Some(Err(error))))
            if error.is_cancelled()
        ));
    }

    #[tokio::test(flavor = "current_thread")]
    async fn abort_requested_up_front_gives_no_grace() {
        let (trigger, listener) = shutdown_signal();
        trigger.abort();
        let exit =
            graceful_service(std::future::pending::<()>(), listener, std::future::pending).await;
        assert!(matches!(
            exit,
            ServiceExit::Shutdown(GraceOutcome::Deadline(Some(Err(error))))
            if error.is_cancelled()
        ));
    }

    #[tokio::test(flavor = "current_thread")]
    async fn dropping_the_trigger_aborts_through_the_shutdown_path() {
        let (trigger, listener) = shutdown_signal();
        let service = tokio::spawn(graceful_service(
            std::future::pending::<()>(),
            listener,
            std::future::pending,
        ));
        tokio::task::yield_now().await;
        drop(trigger);
        let exit = service.await.expect("service task finishes");
        assert!(matches!(
            exit,
            ServiceExit::Shutdown(GraceOutcome::Deadline(Some(Err(error))))
            if error.is_cancelled()
        ));
    }
}
