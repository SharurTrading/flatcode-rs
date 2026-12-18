//! Scheduling, command delivery, and supervision of a single worker.

use std::{collections::BTreeMap, future::Future, num::NonZeroUsize, sync::Arc};

use tokio::{
    runtime::Handle,
    sync::{Mutex, Semaphore, mpsc},
    task::JoinHandle,
};

use super::{eligibility::is_due, store::JobStore};

/// Identity supplied when a job is registered.
pub type JobId = u64;

/// The current state of a job.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum JobState {
    /// Registered and awaiting dispatch.
    Pending,
    /// Dispatched, awaiting start authorization.
    Queued,
    /// Authorized and executing.
    Running,
    /// Execution succeeded.
    Completed,
    /// Cancelled before execution.
    Cancelled,
    /// Execution failed.
    Failed,
    /// Accepted dispatch could not start after worker exit.
    Aborted,
}

/// Whether a scheduling attempt dispatched the job.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Dispatch {
    /// Entered the command queue.
    Accepted,
    /// Still awaiting its scheduled instant.
    NotDue,
}

/// Job scheduling and intake failures.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RunnerError {
    /// The requested job was never submitted.
    UnknownJob,
    /// The requested identifier is already in use.
    DuplicateJob,
    /// The requested transition is not permitted.
    InvalidState,
    /// The bounded command queue is full.
    Full,
    /// The worker no longer receives commands.
    Closed,
    /// The queue capacity exceeds the channel's limit.
    InvalidCapacity,
    /// No asynchronous runtime is available.
    NoRuntime,
}

/// A worker failure reported by the supervisor.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WorkerFailure {
    /// The job executor returned an error.
    Execution,
    /// The worker task could not be joined successfully.
    Join,
    /// An unexpected job state prevented a worker transition.
    Protocol,
}

/// Final job states and any observed worker failure.
#[derive(Debug, Eq, PartialEq)]
pub struct ShutdownReport {
    /// All registered jobs and their final states.
    pub jobs: BTreeMap<JobId, JobState>,
    /// A worker error or an unexpected task exit.
    pub worker_failure: Option<WorkerFailure>,
}

pub(super) struct RunJob(pub(super) JobId);

pub(super) struct JobScheduler {
    queue: mpsc::Sender<RunJob>,
}

impl JobScheduler {
    pub(super) fn new(queue: mpsc::Sender<RunJob>) -> Self {
        Self { queue }
    }

    pub(super) fn dispatch(
        &self,
        id: JobId,
        scheduled_at: u64,
        now: u64,
    ) -> Result<Dispatch, RunnerError> {
        if !is_due(scheduled_at, now) {
            return Ok(Dispatch::NotDue);
        }
        self.queue
            .try_send(RunJob(id))
            .map_err(|error| match error {
                mpsc::error::TrySendError::Full(_) => RunnerError::Full,
                mpsc::error::TrySendError::Closed(_) => RunnerError::Closed,
            })?;
        Ok(Dispatch::Accepted)
    }
}

struct WorkerSupervisor {
    worker: Option<JoinHandle<Result<(), WorkerFailure>>>,
    failure: Option<WorkerFailure>,
}

impl WorkerSupervisor {
    async fn wait(&mut self) -> Result<(), WorkerFailure> {
        if let Some(worker) = self.worker.as_mut() {
            self.failure = match worker.await {
                Ok(result) => result.err(),
                Err(_) => Some(WorkerFailure::Join),
            };
            self.worker = None;
        }
        self.failure.map_or(Ok(()), Err)
    }
}

impl Drop for WorkerSupervisor {
    fn drop(&mut self) {
        if let Some(worker) = &self.worker {
            worker.abort();
        }
    }
}

/// A one-process job runner with one supervised worker.
pub struct Runner {
    store: Arc<Mutex<JobStore>>,
    scheduler: JobScheduler,
    supervisor: WorkerSupervisor,
}

impl Runner {
    /// Creates a runner on the current Tokio runtime with a bounded command queue.
    ///
    /// # Errors
    ///
    /// Returns an error if the runtime is missing or the capacity exceeds the channel limit.
    pub fn new<F, Fut>(capacity: NonZeroUsize, execute: F) -> Result<Self, RunnerError>
    where
        F: FnMut(JobId) -> Fut + Send + 'static,
        Fut: Future<Output = Result<(), WorkerFailure>> + Send + 'static,
    {
        if capacity.get() > Semaphore::MAX_PERMITS {
            return Err(RunnerError::InvalidCapacity);
        }
        let runtime = Handle::try_current().map_err(|_| RunnerError::NoRuntime)?;
        let (queue, commands) = mpsc::channel(capacity.get());
        let store = Arc::new(Mutex::new(JobStore::default()));
        let worker = runtime.spawn(run_worker(Arc::clone(&store), commands, execute));
        Ok(Self {
            store,
            scheduler: JobScheduler::new(queue),
            supervisor: WorkerSupervisor {
                worker: Some(worker),
                failure: None,
            },
        })
    }

    /// Registers a pending job with a scheduled time in milliseconds.
    ///
    /// # Errors
    ///
    /// Returns an error if the job ID is already registered.
    pub async fn submit(&self, id: JobId, scheduled_at: u64) -> Result<(), RunnerError> {
        self.store.lock().await.submit(id, scheduled_at)
    }

    /// Attempts to schedule a pending job at the supplied time in milliseconds.
    ///
    /// If the queue is full, the attempt returns immediately with the job still pending.
    ///
    /// # Errors
    ///
    /// Returns an error for an unknown or non-pending job, or unsuccessful delivery.
    pub async fn dispatch(&self, id: JobId, now: u64) -> Result<Dispatch, RunnerError> {
        self.store.lock().await.dispatch(&self.scheduler, id, now)
    }

    /// Cancels a job that has yet to start.
    ///
    /// # Errors
    ///
    /// Returns an error for an unknown job or one that has already started or terminated.
    pub async fn cancel(&self, id: JobId) -> Result<(), RunnerError> {
        self.store.lock().await.cancel(id)
    }

    /// Returns the current job state.
    ///
    /// # Errors
    ///
    /// Returns an error for an unknown job.
    pub async fn state(&self, id: JobId) -> Result<JobState, RunnerError> {
        self.store.lock().await.state(id)
    }

    /// Joins a worker that is expected to exit, retaining its outcome for shutdown.
    ///
    /// The caller must ensure that the worker can exit, since intake remains open.
    ///
    /// # Errors
    ///
    /// Returns the observed worker failure, if any.
    pub async fn wait_for_worker_exit(&mut self) -> Result<(), WorkerFailure> {
        self.supervisor.wait().await
    }

    /// Closes intake, drains accepted commands and joins the worker.
    pub async fn shutdown(self) -> ShutdownReport {
        let Self {
            store,
            scheduler,
            mut supervisor,
        } = self;
        drop(scheduler);
        let worker_failure = supervisor.wait().await.err();
        let jobs = store.lock().await.finish_shutdown();
        ShutdownReport {
            jobs,
            worker_failure,
        }
    }
}

async fn run_worker<F, Fut>(
    store: Arc<Mutex<JobStore>>,
    mut commands: mpsc::Receiver<RunJob>,
    mut execute: F,
) -> Result<(), WorkerFailure>
where
    F: FnMut(JobId) -> Fut,
    Fut: Future<Output = Result<(), WorkerFailure>>,
{
    while let Some(RunJob(id)) = commands.recv().await {
        let authorized = store.lock().await.authorize_start(id)?;
        if authorized {
            let result = execute(id).await;
            store.lock().await.finish(id, result)?;
            result?;
        }
    }
    Ok(())
}
