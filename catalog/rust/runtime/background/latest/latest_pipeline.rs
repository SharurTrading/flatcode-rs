//! A single-operation latest-wins background pipeline for interactive clients.

use std::{future::Future, sync::Arc};

use tokio::sync::watch;

use crate::{
    revision_mailbox::{Revision, RevisionReceiver},
    revision_status::RevisionStatus,
    shutdown_signal::ShutdownListener,
};

/// Why the background loop stopped.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PipelineExit {
    /// The sole input producer disconnected.
    InputClosed,
    /// All output observers disconnected.
    OutputClosed,
    /// A shutdown request interrupted the loop.
    Shutdown,
}

/// Processes the newest revision, cancelling superseded operations.
///
/// Outputs remain tagged with the input revision. A caller must use
/// `RevisionStatus::current` with its current submission number, since output
/// delivery and submission can race. New input beats a simultaneously ready
/// operation result. Work must tolerate future cancellation. Both drain and
/// abort interrupt this disposable background operation. One process future
/// may exist at any time. No detached tasks are spawned.
///
/// Watch borrows block writers. Release input and output read guards before
/// sending, awaiting or polling the pipeline on the same thread.
pub async fn latest_pipeline<T, R, F>(
    mut input: RevisionReceiver<T>,
    output: watch::Sender<RevisionStatus<R>>,
    mut shutdown: ShutdownListener,
    mut process: impl FnMut(Arc<Revision<T>>) -> F,
) -> PipelineExit
where
    F: Future<Output = R>,
{
    loop {
        let next = input.borrow_and_update().clone();
        if let Some(revision) = next {
            let number = revision.number;
            output.send_replace(RevisionStatus::Running(number));
            let result = tokio::select! {
                biased;
                _ = shutdown.wait_for_shutdown() => {
                    output.send_replace(RevisionStatus::Cancelled(number));
                    return PipelineExit::Shutdown;
                }
                () = output.closed() => return PipelineExit::OutputClosed,
                changed = input.changed() => {
                    if changed.is_err() {
                        output.send_replace(RevisionStatus::Cancelled(number));
                        return PipelineExit::InputClosed;
                    }
                    continue;
                }
                result = process(revision) => result,
            };
            output.send_replace(RevisionStatus::Finished(Revision {
                number,
                value: result,
            }));
        }
        tokio::select! {
            biased;
            _ = shutdown.wait_for_shutdown() => return PipelineExit::Shutdown,
            () = output.closed() => return PipelineExit::OutputClosed,
            changed = input.changed() => {
                if changed.is_err() {
                    return PipelineExit::InputClosed;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        revision_mailbox::revision_mailbox, revision_status::CurrentStatus,
        shutdown_signal::shutdown_signal,
    };
    use tokio::sync::{Semaphore, mpsc};

    #[tokio::test(flavor = "current_thread")]
    async fn supersedes_in_flight_revisions_and_cancels_pending_work_on_shutdown() {
        let (mut publisher, input) = revision_mailbox();
        let (output, mut status) = watch::channel(RevisionStatus::Idle);
        let (trigger, shutdown) = shutdown_signal();
        let gate = Arc::new(Semaphore::new(0));
        let (started, mut starts) = mpsc::channel(3);
        publisher
            .submit("old")
            .expect("receiver accepts new revision");
        let worker = tokio::spawn(latest_pipeline(input, output, shutdown, {
            let gate = Arc::clone(&gate);
            move |revision| {
                let gate = Arc::clone(&gate);
                let started = started.clone();
                async move {
                    started
                        .send(revision.number)
                        .await
                        .expect("receiving task is active");
                    let permit = gate.acquire().await.expect("gate remains open");
                    permit.forget();
                    revision.value
                }
            }
        }));
        assert_eq!(starts.recv().await, Some(1));
        publisher
            .submit("middle")
            .expect("receiver accepts new revision");
        publisher
            .submit("new")
            .expect("receiver accepts new revision");
        assert_eq!(starts.recv().await, Some(3));
        gate.add_permits(1);
        let finished = status
            .wait_for(|state| matches!(state, RevisionStatus::Finished(_)))
            .await
            .expect("pipeline publishes finished revision");
        assert_eq!(
            finished.current(publisher.current()),
            CurrentStatus::Finished(&"new")
        );
        drop(finished);

        publisher
            .submit("pending")
            .expect("receiver accepts new revision");
        assert_eq!(
            status.borrow().current(publisher.current()),
            CurrentStatus::Pending
        );
        assert_eq!(starts.recv().await, Some(4));
        trigger.abort();
        assert_eq!(
            worker.await.expect("pipeline task completes without panic"),
            PipelineExit::Shutdown
        );
        assert_eq!(status.borrow().current(Some(4)), CurrentStatus::Cancelled);
    }

    #[tokio::test(flavor = "current_thread")]
    async fn closed_input_terminates_pipeline() {
        let (publisher, input) = revision_mailbox::<u8>();
        let (output, status) = watch::channel(RevisionStatus::<()>::Idle);
        let (_trigger, shutdown) = shutdown_signal();
        drop(publisher);
        assert_eq!(
            latest_pipeline(input, output, shutdown, |_| std::future::ready(())).await,
            PipelineExit::InputClosed
        );
        drop(status);
    }
}
