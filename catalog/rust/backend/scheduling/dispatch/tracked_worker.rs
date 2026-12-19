//! One FIFO worker with a read-only progress and outcome handle per submission.

use crate::fence_counter::Fence;
use crate::serial_worker::SerialWorker;
pub use crate::serial_worker::WorkerRejection;
use std::{
    io,
    num::NonZeroUsize,
    sync::{Arc, Mutex, MutexGuard, PoisonError, Weak},
    thread,
};

/// An in-memory observation of one submission. Intermediate updates may be skipped.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WorkStatus<P, R, E> {
    /// Accepted and awaiting the processor.
    Queued,
    /// Processing, with the most recent caller-defined progress value, if any.
    Running(Option<P>),
    /// The processor returned a result.
    Succeeded(R),
    /// The processor returned an error. Later work can still run.
    Failed(E),
    /// Withdrawn before the processor took the item.
    Cancelled,
    /// The processor exited without producing an outcome for this item.
    Interrupted,
}

struct Updates<S>(Mutex<Arc<S>>);

impl<S> Updates<S> {
    fn lock(&self) -> MutexGuard<'_, Arc<S>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn publish(&self, status: S) {
        let next = Arc::new(status);
        // Drop the previous caller-owned value outside the lock.
        let previous = std::mem::replace(&mut *self.lock(), next);
        drop(previous);
    }
}

/// A receipt for one submission. Keep it alongside the application's own record.
/// Dropping this handle releases the observer without cancelling the work.
pub struct WorkHandle<P, R, E> {
    ticket: Fence,
    processor: Weak<()>,
    updates: Arc<Updates<WorkStatus<P, R, E>>>,
}

impl<P, R, E> WorkHandle<P, R, E> {
    /// Reads the latest immutable snapshot, including after shutdown.
    /// A queued observation does not reserve the right to cancel.
    #[must_use]
    pub fn status(&self) -> Arc<WorkStatus<P, R, E>> {
        let latest = self.updates.lock();
        if self.processor.strong_count() == 0
            && matches!(latest.as_ref(), WorkStatus::Queued | WorkStatus::Running(_))
        {
            return Arc::new(WorkStatus::Interrupted);
        }
        Arc::clone(&latest)
    }
}

struct Submission<T, P, R, E> {
    input: T,
    updates: Arc<Updates<WorkStatus<P, R, E>>>,
}

// Only the running processor owns a strong reference. Its exit signals pending handles.
struct Processor<F> {
    process: F,
    lifetime: Arc<()>,
}

impl<F> Processor<F> {
    fn run<T, P, R, E>(&mut self, job: Submission<T, P, R, E>)
    where
        F: FnMut(T, &dyn Fn(P)) -> Result<R, E>,
    {
        let updates = job.updates;
        updates.publish(WorkStatus::Running(None));
        let result = (self.process)(job.input, &|progress| {
            updates.publish(WorkStatus::Running(Some(progress)));
        });
        updates.publish(result.map_or_else(WorkStatus::Failed, WorkStatus::Succeeded));
    }
}

/// Run blocking work serially. The application chooses all four types, owns
/// durable identity and decides how to interpret progress or recover on restart.
/// Dropping the worker requests a drain without waiting. Call shutdown to join.
pub struct TrackedWorker<T, P, R, E> {
    processor: Weak<()>,
    worker: SerialWorker<Submission<T, P, R, E>>,
}

impl<T, P, R, E> TrackedWorker<T, P, R, E>
where
    T: Send + 'static,
    P: Send + Sync + 'static,
    R: Send + Sync + 'static,
    E: Send + Sync + 'static,
{
    /// Starts a dedicated thread. The waiting limit excludes the active item.
    /// Report values in the application's units. Each report replaces the last.
    ///
    /// # Errors
    /// Returns the OS error if the thread cannot start.
    pub fn start(
        waiting: NonZeroUsize,
        process: impl FnMut(T, &dyn Fn(P)) -> Result<R, E> + Send + 'static,
    ) -> io::Result<Self> {
        let mut handler = Processor {
            process,
            lifetime: Arc::new(()),
        };
        let processor = Arc::downgrade(&handler.lifetime);
        let worker = SerialWorker::start(waiting, move |job| handler.run(job))?;
        Ok(Self { processor, worker })
    }

    /// Submits work and returns its observation handle immediately after admission.
    ///
    /// # Errors
    /// Returns the original input on queue saturation, processor exit or ticket exhaustion.
    pub fn try_submit(&self, input: T) -> Result<WorkHandle<P, R, E>, WorkerRejection<T>> {
        if self.processor.strong_count() == 0 {
            return Err(WorkerRejection::Stopped(input));
        }
        let updates = Arc::new(Updates(Mutex::new(Arc::new(WorkStatus::Queued))));
        let job = Submission {
            input,
            updates: Arc::clone(&updates),
        };
        let ticket = self.worker.try_submit(job).map_err(|error| match error {
            WorkerRejection::Full(job) => WorkerRejection::Full(job.input),
            WorkerRejection::Stopped(job) => WorkerRejection::Stopped(job.input),
            WorkerRejection::Exhausted(job) => WorkerRejection::Exhausted(job.input),
        })?;
        Ok(WorkHandle {
            ticket,
            updates,
            processor: self.processor.clone(),
        })
    }

    /// Withdraws this worker's waiting item and returns the original input.
    /// Foreign, already taken and terminal handles return `None`.
    #[must_use]
    pub fn cancel(&self, handle: &WorkHandle<P, R, E>) -> Option<T> {
        if !self.processor.ptr_eq(&handle.processor) {
            return None;
        }
        // Serialize withdrawal with observations of processor exit.
        let mut status = handle.updates.lock();
        if self.processor.strong_count() == 0 {
            return None;
        }
        let job = self.worker.cancel(handle.ticket)?;
        *status = Arc::new(WorkStatus::Cancelled);
        Some(job.input)
    }

    /// Drains and joins. All accepted handles have terminal states after return.
    ///
    /// # Errors
    /// Returns the panic payload if the processor panicked.
    ///
    /// # Panics
    /// May panic on an attempt to join the processor from its own thread.
    pub fn shutdown(self) -> thread::Result<()> {
        self.worker.shutdown()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{sync::mpsc, time::Duration};

    const TIMEOUT: Duration = Duration::from_secs(5);

    #[test]
    fn progress_snapshots_stay_readable_and_cancellation_frees_a_slot() {
        let (started, running) = mpsc::channel();
        let (release, pause) = mpsc::channel();
        let worker = TrackedWorker::start(NonZeroUsize::MIN, move |item: String, report| {
            started.send(item.clone()).unwrap();
            if item == "map" {
                pause.recv_timeout(TIMEOUT).unwrap();
                report("labels");
                started.send("progress".into()).unwrap();
                pause.recv_timeout(TIMEOUT).unwrap();
            }
            Ok::<_, ()>(item.len())
        })
        .unwrap();
        let map = worker.try_submit("map".to_owned()).unwrap();
        assert_eq!(running.recv_timeout(TIMEOUT).unwrap(), "map");
        assert_eq!(*map.status(), WorkStatus::Running(None));
        let draft = worker.try_submit("draft".to_owned()).unwrap();
        assert_eq!(*draft.status(), WorkStatus::Queued);
        let Err(WorkerRejection::Full(retry)) = worker.try_submit("index".to_owned()) else {
            panic!("the only waiting slot holds the draft");
        };
        assert_eq!(worker.cancel(&map), None);
        assert_eq!(worker.cancel(&draft).as_deref(), Some("draft"));
        assert_eq!(*draft.status(), WorkStatus::Cancelled);
        let index = worker.try_submit(retry).unwrap();
        assert_eq!(worker.cancel(&draft), None);
        release.send(()).unwrap();
        assert_eq!(running.recv_timeout(TIMEOUT).unwrap(), "progress");
        let snapshot = map.status();
        release.send(()).unwrap();
        worker.shutdown().unwrap();
        assert_eq!(*snapshot, WorkStatus::Running(Some("labels")));
        assert_eq!(*map.status(), WorkStatus::Succeeded(3));
        assert_eq!(*index.status(), WorkStatus::Succeeded(5));
        assert_eq!(running.into_iter().collect::<Vec<_>>(), ["index"]);
    }

    #[test]
    fn a_processor_error_preserves_its_payload_and_does_not_stop_later_work() {
        let worker = TrackedWorker::start(NonZeroUsize::new(2).unwrap(), |path, _: &dyn Fn(())| {
            if path == "draft" {
                Err("not approved")
            } else {
                Ok(path)
            }
        })
        .unwrap();
        let draft = worker.try_submit("draft").unwrap();
        let final_copy = worker.try_submit("final").unwrap();
        worker.shutdown().unwrap();
        assert_eq!(*draft.status(), WorkStatus::Failed("not approved"));
        assert_eq!(*final_copy.status(), WorkStatus::Succeeded("final"));
    }

    #[test]
    fn a_ticket_from_another_worker_cannot_cancel_the_same_local_number() {
        let first = TrackedWorker::start(NonZeroUsize::new(2).unwrap(), |(), _: &dyn Fn(())| {
            Ok::<_, ()>(())
        })
        .unwrap();
        first.try_submit(()).unwrap();
        let foreign = first.try_submit(()).unwrap();
        first.shutdown().unwrap();

        let (started, running) = mpsc::channel();
        let (release, pause) = mpsc::channel();
        let second = TrackedWorker::start(NonZeroUsize::MIN, move |(), _: &dyn Fn(())| {
            started.send(()).unwrap();
            pause.recv_timeout(TIMEOUT).unwrap();
            Ok::<_, ()>(())
        })
        .unwrap();
        second.try_submit(()).unwrap();
        running.recv_timeout(TIMEOUT).unwrap();
        let local = second.try_submit(()).unwrap();
        assert_eq!(second.cancel(&foreign), None);
        assert_eq!(second.cancel(&local), Some(()));
        release.send(()).unwrap();
        second.shutdown().unwrap();
        assert_eq!(*foreign.status(), WorkStatus::Succeeded(()));
    }

    #[test]
    fn a_panicking_processor_interrupts_active_and_waiting_handles() {
        let (release, pause) = mpsc::channel();
        let worker =
            TrackedWorker::start(NonZeroUsize::new(3).unwrap(), move |job, _: &dyn Fn(())| {
                if job == "broken" {
                    pause.recv_timeout(TIMEOUT).unwrap();
                    panic!("processor failed");
                }
                Ok::<_, ()>(job)
            })
            .unwrap();
        let done = worker.try_submit("done").unwrap();
        let broken = worker.try_submit("broken").unwrap();
        let pending = worker.try_submit("pending").unwrap();
        release.send(()).unwrap();
        assert!(worker.shutdown().is_err());
        assert_eq!(*done.status(), WorkStatus::Succeeded("done"));
        assert_eq!(*broken.status(), WorkStatus::Interrupted);
        assert_eq!(*pending.status(), WorkStatus::Interrupted);
    }
}
