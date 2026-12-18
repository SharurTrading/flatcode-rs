//! Typed, nonblocking client boundary for the shared job runner.

use std::{
    collections::BTreeMap,
    io,
    num::NonZeroUsize,
    sync::{Arc, Mutex, TryLockError, mpsc as thread_channel},
    thread::{self, JoinHandle},
    time::Duration,
};

use tokio::{
    runtime::Builder,
    sync::{mpsc, oneshot, watch},
    time::{self, MissedTickBehavior},
};

use super::runner::{
    Dispatch, JobId, JobState, ProgressReporter, Runner, RunnerError, ShutdownReport, WorkerFailure,
};

pub use super::runner::JobSnapshot;

const REQUEST_CAPACITY: usize = 32;
const SNAPSHOT_INTERVAL: Duration = Duration::from_millis(25);
const WORK_STEP: Duration = Duration::from_millis(250);

/// Commands accepted by the service.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Command {
    /// Register a job and attempt dispatch at the supplied clock instant.
    Submit {
        /// Client-supplied unique job identity.
        id: JobId,
        /// Scheduled time in milliseconds.
        scheduled_at: u64,
        /// Current time in milliseconds, on the same clock.
        now: u64,
    },
    /// Retry dispatch of an existing pending job.
    Dispatch {
        /// Existing job identity.
        id: JobId,
        /// Current time in milliseconds.
        now: u64,
    },
    /// Cancel pending or queued work.
    Cancel {
        /// Existing job identity.
        id: JobId,
    },
    /// Report a progress observation. The store rejects results for jobs no longer running.
    ReportProgress {
        /// Existing job identity.
        id: JobId,
        /// Progress percentage in the range 0 through 99.
        progress: u8,
    },
    /// Stall the worker before further work starts or progress is reported.
    Pause,
    /// Allow the worker to continue.
    Resume,
    /// Close intake, resume a stalled worker and drain accepted work.
    Shutdown,
}

/// A response to one service command, correlated by job identity where applicable.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Reply {
    /// The result of registering and attempting to dispatch a new job.
    Submitted {
        /// Submitted job identity.
        id: JobId,
        /// Registration or dispatch result. A full queue leaves the new job pending.
        dispatch: Result<Dispatch, RunnerError>,
    },
    /// The result of a dispatch attempt.
    Dispatched {
        /// Existing job identity.
        id: JobId,
        /// The scheduling and delivery outcome.
        result: Result<Dispatch, RunnerError>,
    },
    /// The result of a cancellation attempt.
    Cancelled {
        /// Existing job identity.
        id: JobId,
        /// The cancellation outcome.
        result: Result<(), RunnerError>,
    },
    /// The result of reporting progress.
    ProgressReported {
        /// Existing job identity.
        id: JobId,
        /// The store's acceptance or rejection of the report.
        result: Result<(), RunnerError>,
    },
    /// The worker is paused.
    Paused,
    /// The worker is running or ready.
    Resumed,
    /// Intake has closed. Accepted jobs will be drained before the service stops.
    ShuttingDown,
}

/// An immutable, complete view of the service at a monotonically ordered revision.
#[derive(Debug, Default, Eq, PartialEq)]
pub struct Snapshot {
    /// Increases whenever the observable state changes.
    pub revision: u64,
    /// All registered jobs, keyed by identity.
    pub jobs: BTreeMap<JobId, JobSnapshot>,
    /// Worker execution is paused.
    pub paused: bool,
    /// Intake is closed and the worker has been joined.
    pub stopped: bool,
    /// An observed worker failure, if any.
    pub worker_failure: Option<WorkerFailure>,
}

impl Snapshot {
    /// Returns the number of jobs that have been cancelled.
    #[must_use]
    pub fn cancelled_count(&self) -> usize {
        self.jobs
            .values()
            .filter(|job| job.state == JobState::Cancelled)
            .count()
    }
}

/// Service startup, admission and supervision failures.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ServiceError {
    /// The runner could not be constructed.
    Runner(RunnerError),
    /// The service runtime could not be initialized.
    Runtime(io::ErrorKind),
    /// The service thread could not be created.
    ThreadStart(io::ErrorKind),
    /// The service thread exited unexpectedly.
    ThreadJoin,
    /// The bounded service mailbox cannot accept another request immediately.
    Full,
    /// The service no longer accepts requests.
    Closed,
    /// The snapshot revision counter is exhausted.
    RevisionExhausted,
}

struct Request {
    command: Command,
    reply: oneshot::Sender<Reply>,
}

/// A client for a separately supervised service thread.
///
/// Requests use a bounded mailbox distinct from the runner's work queue.
pub struct Service {
    requests: Mutex<Option<mpsc::Sender<Request>>>,
    snapshots: watch::Receiver<Arc<Snapshot>>,
    thread: JoinHandle<Result<ShutdownReport, ServiceError>>,
}

impl Service {
    /// Starts the service with a bounded work queue and one supervised worker.
    ///
    /// Startup waits for the service runtime to initialize.
    ///
    /// # Errors
    ///
    /// Returns an error if the runner, runtime or service thread cannot be initialized.
    pub fn start(capacity: NonZeroUsize) -> Result<Self, ServiceError> {
        let (requests, commands) = mpsc::channel(REQUEST_CAPACITY);
        let (updates, snapshots) = watch::channel(Arc::new(Snapshot::default()));
        let (initialized, ready) = thread_channel::sync_channel(1);
        let thread = thread::Builder::new()
            .name("job-service".into())
            .spawn(move || {
                let runtime = Builder::new_current_thread()
                    .enable_time()
                    .build()
                    .map_err(|error| ServiceError::Runtime(error.kind()))?;
                let runner = {
                    let _runtime = runtime.enter();
                    Runner::with_progress(capacity, |_, progress| execute_job(progress))
                        .map_err(ServiceError::Runner)?
                };
                initialized.send(()).map_err(|_| ServiceError::Closed)?;
                runtime.block_on(serve(runner, commands, updates))
            })
            .map_err(|error| ServiceError::ThreadStart(error.kind()))?;
        if ready.recv().is_err() {
            return match thread.join() {
                Ok(Err(error)) => Err(error),
                Ok(Ok(_)) | Err(_) => Err(ServiceError::ThreadJoin),
            };
        }
        Ok(Self {
            requests: Mutex::new(Some(requests)),
            snapshots,
            thread,
        })
    }

    /// Attempts to submit a service command without waiting for execution.
    ///
    /// The caller can poll the returned receiver for the eventual typed reply.
    ///
    /// # Errors
    ///
    /// Returns `Full` when the mailbox cannot immediately accept the command,
    /// or `Closed` after intake closes.
    pub fn request(&self, command: Command) -> Result<oneshot::Receiver<Reply>, ServiceError> {
        let mut intake = self.requests.try_lock().map_err(|error| match error {
            TryLockError::WouldBlock => ServiceError::Full,
            TryLockError::Poisoned(_) => ServiceError::Closed,
        })?;
        let requests = intake.as_ref().ok_or(ServiceError::Closed)?;
        let (reply, response) = oneshot::channel();
        requests
            .try_send(Request { command, reply })
            .map_err(|error| match error {
                mpsc::error::TrySendError::Full(_) => ServiceError::Full,
                mpsc::error::TrySendError::Closed(_) => ServiceError::Closed,
            })?;
        if command == Command::Shutdown {
            *intake = None;
        }
        Ok(response)
    }

    /// Returns a shared reference to the latest complete snapshot.
    #[must_use]
    pub fn snapshot(&self) -> Arc<Snapshot> {
        Arc::clone(&self.snapshots.borrow())
    }

    /// Closes intake and waits for all accepted work and the service thread to finish.
    ///
    /// Call outside the UI render loop. This also works after a shutdown command.
    ///
    /// # Errors
    ///
    /// Returns an error if the service thread exits unexpectedly or cannot publish its
    /// final result.
    pub fn shutdown(self) -> Result<ShutdownReport, ServiceError> {
        let Self {
            requests,
            snapshots: _,
            thread,
        } = self;
        drop(requests);
        thread.join().map_err(|_| ServiceError::ThreadJoin)?
    }
}

async fn serve(
    mut runner: Runner,
    mut commands: mpsc::Receiver<Request>,
    updates: watch::Sender<Arc<Snapshot>>,
) -> Result<ShutdownReport, ServiceError> {
    let result = run_requests(&mut runner, &mut commands, &updates).await;
    commands.close();
    let (report, jobs) = runner.shutdown_with_snapshot().await;
    result?;
    publish(&updates, jobs, false, true, report.worker_failure)?;
    Ok(report)
}

async fn run_requests(
    runner: &mut Runner,
    commands: &mut mpsc::Receiver<Request>,
    updates: &watch::Sender<Arc<Snapshot>>,
) -> Result<(), ServiceError> {
    let mut paused = false;
    let mut worker_failure = None;
    let mut ticks = time::interval(SNAPSHOT_INTERVAL);
    ticks.set_missed_tick_behavior(MissedTickBehavior::Skip);
    loop {
        let request = tokio::select! {
            request = commands.recv() => match request {
                Some(request) => Some(request),
                None => return Ok(()),
            },
            _ = ticks.tick() => None,
        };
        let response = if let Some(Request { command, reply }) = request {
            Some((reply, execute_command(runner, command, &mut paused).await))
        } else {
            None
        };
        if runner.worker_finished() {
            worker_failure = runner.wait_for_worker_exit().await.err();
        }
        publish(
            updates,
            runner.snapshot().await,
            paused,
            false,
            worker_failure,
        )?;
        // A reply confirms the corresponding state has already been published.
        if let Some((response, reply)) = response {
            let stopping = reply == Reply::ShuttingDown;
            let _ = response.send(reply);
            if stopping {
                return Ok(());
            }
        }
    }
}

async fn execute_command(runner: &Runner, command: Command, paused: &mut bool) -> Reply {
    match command {
        Command::Submit {
            id,
            scheduled_at,
            now,
        } => {
            let dispatch = match runner.submit(id, scheduled_at).await {
                Ok(()) => runner.dispatch(id, now).await,
                Err(error) => Err(error),
            };
            Reply::Submitted { id, dispatch }
        }
        Command::Dispatch { id, now } => Reply::Dispatched {
            id,
            result: runner.dispatch(id, now).await,
        },
        Command::Cancel { id } => Reply::Cancelled {
            id,
            result: runner.cancel(id).await,
        },
        Command::ReportProgress { id, progress } => Reply::ProgressReported {
            id,
            result: runner.report_progress(id, progress).await,
        },
        Command::Pause => {
            runner.set_paused(true);
            *paused = true;
            Reply::Paused
        }
        Command::Resume => {
            runner.set_paused(false);
            *paused = false;
            Reply::Resumed
        }
        Command::Shutdown => {
            *paused = false;
            runner.set_paused(false);
            Reply::ShuttingDown
        }
    }
}

fn publish(
    updates: &watch::Sender<Arc<Snapshot>>,
    jobs: BTreeMap<JobId, JobSnapshot>,
    paused: bool,
    stopped: bool,
    worker_failure: Option<WorkerFailure>,
) -> Result<(), ServiceError> {
    let previous = Arc::clone(&updates.borrow());
    if previous.jobs == jobs
        && previous.paused == paused
        && previous.stopped == stopped
        && previous.worker_failure == worker_failure
    {
        return Ok(());
    }
    let revision = previous
        .revision
        .checked_add(1)
        .ok_or(ServiceError::RevisionExhausted)?;
    updates.send_replace(Arc::new(Snapshot {
        revision,
        jobs,
        paused,
        stopped,
        worker_failure,
    }));
    Ok(())
}

async fn execute_job(mut progress: ProgressReporter) -> Result<(), WorkerFailure> {
    for percent in [25, 50, 75] {
        time::sleep(WORK_STEP).await;
        progress.wait_until_resumed().await?;
        progress.report(percent).await?;
    }
    time::sleep(WORK_STEP).await;
    progress.wait_until_resumed().await
}
