//! Independent job runner scenarios using controlled timestamps and worker gates.

use std::collections::BTreeMap;
use std::num::NonZeroUsize;
use std::sync::Arc;
use std::time::Duration;

use tokio::sync::{Notify, mpsc, oneshot};
use tokio::time::timeout;

use super::runner::{Dispatch, JobId, JobState, Runner, RunnerError, WorkerFailure};

const FIRST_JOB: JobId = 1;
const TEST_BUDGET: Duration = Duration::from_secs(10);

fn gated_runner(
    capacity: NonZeroUsize,
    mut first_job_failure: Option<WorkerFailure>,
) -> (Runner, Arc<Notify>, mpsc::UnboundedReceiver<JobId>) {
    let release_first_job = Arc::new(Notify::new());
    let worker_release = Arc::clone(&release_first_job);
    let (started, observed) = mpsc::unbounded_channel();
    let runner = Runner::new(capacity, move |id| {
        let release = Arc::clone(&worker_release);
        let started = started.clone();
        let failure = if id == FIRST_JOB {
            first_job_failure.take()
        } else {
            None
        };
        async move {
            started.send(id).expect("record worker start");
            if id == FIRST_JOB {
                release.notified().await;
            }
            if let Some(failure) = failure {
                Err(failure)
            } else {
                Ok(())
            }
        }
    })
    .expect("construct runner");
    (runner, release_first_job, observed)
}

#[tokio::test]
async fn worker_starts_only_eligible_jobs_at_and_after_the_due_boundary() {
    timeout(TEST_BUDGET, async {
        let (runner, release, mut observed) = gated_runner(NonZeroUsize::MIN, None);
        runner.submit(FIRST_JOB, 1_000).await.expect("submit first");
        runner.submit(2, 1_000).await.expect("submit second");
        runner.submit(3, 5_000).await.expect("submit future job");

        assert_eq!(runner.dispatch(FIRST_JOB, 999).await, Ok(Dispatch::NotDue));
        assert_eq!(runner.state(FIRST_JOB).await, Ok(JobState::Pending));
        assert_eq!(runner.dispatch(3, 1_001).await, Ok(Dispatch::NotDue));
        assert!(matches!(
            observed.try_recv(),
            Err(mpsc::error::TryRecvError::Empty)
        ));

        assert_eq!(
            runner.dispatch(FIRST_JOB, 1_000).await,
            Ok(Dispatch::Accepted)
        );
        assert_eq!(observed.recv().await, Some(FIRST_JOB));
        assert_eq!(runner.dispatch(2, 1_001).await, Ok(Dispatch::Accepted));
        release.notify_one();

        let report = runner.shutdown().await;
        assert_eq!(observed.recv().await, Some(2));
        assert_eq!(observed.recv().await, None);
        assert_eq!(report.worker_failure, None);
        assert_eq!(
            report.jobs,
            BTreeMap::from([
                (FIRST_JOB, JobState::Completed),
                (2, JobState::Completed),
                (3, JobState::Pending),
            ])
        );
    })
    .await
    .expect("due-boundary scenario completed");
}

#[tokio::test]
async fn full_queue_preserves_pending_jobs_and_shutdown_drains_accepted_jobs_in_order() {
    timeout(TEST_BUDGET, async {
        let capacity = NonZeroUsize::new(2).expect("queue capacity");
        let (runner, release, mut observed) = gated_runner(capacity, None);
        for id in [FIRST_JOB, 2, 3, 4] {
            runner.submit(id, 1_000).await.expect("submit job");
        }
        assert_eq!(
            runner.dispatch(FIRST_JOB, 1_000).await,
            Ok(Dispatch::Accepted)
        );
        assert_eq!(observed.recv().await, Some(FIRST_JOB));
        assert_eq!(runner.dispatch(2, 1_000).await, Ok(Dispatch::Accepted));
        assert_eq!(runner.dispatch(3, 1_000).await, Ok(Dispatch::Accepted));
        assert_eq!(runner.dispatch(4, 1_000).await, Err(RunnerError::Full));
        assert_eq!(runner.state(4).await, Ok(JobState::Pending));

        let (shutdown_started, shutdown_requested) = oneshot::channel();
        let shutdown = tokio::spawn(async move {
            shutdown_started.send(()).expect("observe shutdown request");
            runner.shutdown().await
        });
        shutdown_requested
            .await
            .expect("shutdown requested at capacity");
        release.notify_one();

        let report = shutdown.await.expect("join shutdown");
        assert_eq!(observed.recv().await, Some(2));
        assert_eq!(observed.recv().await, Some(3));
        assert_eq!(observed.recv().await, None);
        assert_eq!(report.worker_failure, None);
        assert_eq!(
            report.jobs,
            BTreeMap::from([
                (FIRST_JOB, JobState::Completed),
                (2, JobState::Completed),
                (3, JobState::Completed),
                (4, JobState::Pending),
            ])
        );
    })
    .await
    .expect("queue and shutdown scenario completed");
}

#[tokio::test]
async fn cancelled_queued_job_never_starts_and_duplicate_dispatch_cannot_start_twice() {
    timeout(TEST_BUDGET, async {
        let capacity = NonZeroUsize::new(2).expect("queue capacity");
        let (runner, release, mut observed) = gated_runner(capacity, None);
        for id in [FIRST_JOB, 2, 3] {
            runner.submit(id, 1_000).await.expect("submit job");
        }
        assert_eq!(
            runner.dispatch(FIRST_JOB, 1_000).await,
            Ok(Dispatch::Accepted)
        );
        assert_eq!(observed.recv().await, Some(FIRST_JOB));
        assert_eq!(
            runner.dispatch(FIRST_JOB, 1_001).await,
            Err(RunnerError::InvalidState)
        );
        assert_eq!(runner.dispatch(2, 1_000).await, Ok(Dispatch::Accepted));
        assert_eq!(
            runner.dispatch(2, 1_000).await,
            Err(RunnerError::InvalidState)
        );
        runner.cancel(2).await.expect("cancel queued job");
        assert_eq!(runner.state(2).await, Ok(JobState::Cancelled));
        assert_eq!(runner.dispatch(3, 1_000).await, Ok(Dispatch::Accepted));
        release.notify_one();

        let report = runner.shutdown().await;
        assert_eq!(observed.recv().await, Some(3));
        assert_eq!(observed.recv().await, None);
        assert_eq!(report.worker_failure, None);
        assert_eq!(
            report.jobs,
            BTreeMap::from([
                (FIRST_JOB, JobState::Completed),
                (2, JobState::Cancelled),
                (3, JobState::Completed),
            ])
        );
    })
    .await
    .expect("cancellation scenario completed");
}

#[tokio::test]
async fn failed_worker_closes_dispatch_and_shutdown_accounts_for_all_outstanding_jobs() {
    timeout(TEST_BUDGET, async {
        let (mut runner, release, mut observed) =
            gated_runner(NonZeroUsize::MIN, Some(WorkerFailure::Execution));
        for id in [FIRST_JOB, 2, 3] {
            runner.submit(id, 1_000).await.expect("submit job");
        }
        assert_eq!(
            runner.dispatch(FIRST_JOB, 1_000).await,
            Ok(Dispatch::Accepted)
        );
        assert_eq!(observed.recv().await, Some(FIRST_JOB));
        assert_eq!(runner.dispatch(2, 1_000).await, Ok(Dispatch::Accepted));
        assert_eq!(runner.dispatch(3, 1_000).await, Err(RunnerError::Full));
        release.notify_one();

        assert_eq!(
            runner.wait_for_worker_exit().await,
            Err(WorkerFailure::Execution)
        );
        assert_eq!(runner.dispatch(3, 1_001).await, Err(RunnerError::Closed));
        let report = runner.shutdown().await;
        assert_eq!(observed.recv().await, None);
        assert_eq!(report.worker_failure, Some(WorkerFailure::Execution));
        assert_eq!(
            report.jobs,
            BTreeMap::from([
                (FIRST_JOB, JobState::Failed),
                (2, JobState::Aborted),
                (3, JobState::Pending),
            ])
        );
    })
    .await
    .expect("worker failure scenario completed");
}
