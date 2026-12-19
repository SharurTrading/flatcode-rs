//! A serial worker with progress and outcome records under caller-owned keys.

pub use crate::tracked_worker::WorkStatus;
use crate::tracked_worker::{TrackedWorker, WorkHandle, WorkerRejection};
use std::{collections::BTreeMap, fmt, io, num::NonZeroUsize, sync::Arc, thread};

/// An unaccepted submission, retaining both the original key and input.
pub enum SubmitError<K, T> {
    /// The key already has a retained record, including a terminal record.
    Duplicate(K, T),
    /// Every waiting slot is occupied.
    Full(K, T),
    /// The processor has stopped.
    Stopped(K, T),
    /// The worker has no unused tickets left.
    Exhausted(K, T),
}

impl<K, T> SubmitError<K, T> {
    /// Recovers the original key and input for retry or other caller handling.
    #[must_use]
    pub fn into_parts(self) -> (K, T) {
        match self {
            Self::Duplicate(key, input)
            | Self::Full(key, input)
            | Self::Stopped(key, input)
            | Self::Exhausted(key, input) => (key, input),
        }
    }
}

impl<K, T> fmt::Display for SubmitError<K, T> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::Duplicate(..) => "job key is already retained",
            Self::Full(..) => "worker queue is full",
            Self::Stopped(..) => "worker stopped",
            Self::Exhausted(..) => "worker tickets exhausted",
        })
    }
}

impl<K, T> fmt::Debug for SubmitError<K, T> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, formatter)
    }
}

impl<K, T> std::error::Error for SubmitError<K, T> {}

/// In-memory job records for a dedicated serial processor.
///
/// The waiting limit excludes the active item. Retained history has no capacity
/// limit: terminal records occupy their keys until explicitly forgotten. Dropping
/// the board requests a drain and discards its records. Call shutdown to join.
pub struct JobBoard<K, T, P, R, E> {
    rows: BTreeMap<K, WorkHandle<P, R, E>>,
    worker: TrackedWorker<T, P, R, E>,
}

impl<K, T, P, R, E> JobBoard<K, T, P, R, E>
where
    K: Ord,
    T: Send + 'static,
    P: Send + Sync + 'static,
    R: Send + Sync + 'static,
    E: Send + Sync + 'static,
{
    /// Starts with an empty board. The processor can publish caller-defined progress.
    ///
    /// # Errors
    /// Returns the OS error if the thread cannot start.
    pub fn start(
        waiting: NonZeroUsize,
        process: impl FnMut(T, &dyn Fn(P)) -> Result<R, E> + Send + 'static,
    ) -> io::Result<Self> {
        Ok(Self {
            rows: BTreeMap::new(),
            worker: TrackedWorker::start(waiting, process)?,
        })
    }

    /// Admits work and retains a record under its key without waiting for completion.
    ///
    /// # Errors
    /// Returns the original key and input if the key is retained, the queue is full,
    /// the processor has stopped or its tickets are exhausted.
    pub fn submit(&mut self, key: K, input: T) -> Result<(), SubmitError<K, T>> {
        // Checking first preserves the incoming key on duplicate rejection.
        if self.rows.contains_key(&key) {
            return Err(SubmitError::Duplicate(key, input));
        }
        match self.worker.try_submit(input) {
            Ok(handle) => {
                self.rows.insert(key, handle);
                Ok(())
            }
            Err(WorkerRejection::Full(input)) => Err(SubmitError::Full(key, input)),
            Err(WorkerRejection::Stopped(input)) => Err(SubmitError::Stopped(key, input)),
            Err(WorkerRejection::Exhausted(input)) => Err(SubmitError::Exhausted(key, input)),
        }
    }

    /// Reads the latest immutable observation for a retained key.
    #[must_use]
    pub fn status(&self, key: &K) -> Option<Arc<WorkStatus<P, R, E>>> {
        self.rows.get(key).map(WorkHandle::status)
    }

    /// Withdraws waiting work, returning its input and retaining a cancelled record.
    /// Returns `None` for absent, already taken or terminal work.
    #[must_use]
    pub fn cancel(&self, key: &K) -> Option<T> {
        self.rows
            .get(key)
            .and_then(|handle| self.worker.cancel(handle))
    }

    /// Observes retained records in key order. Updates may occur between observations,
    /// so the iteration is non-atomic.
    pub fn iter(&self) -> impl Iterator<Item = (&K, Arc<WorkStatus<P, R, E>>)> {
        self.rows.iter().map(|(key, handle)| (key, handle.status()))
    }

    /// Removes a terminal record and releases its key for reuse.
    /// Returns whether a record was removed.
    pub fn forget(&mut self, key: &K) -> bool {
        let Some(status) = self.status(key) else {
            return false;
        };
        match status.as_ref() {
            WorkStatus::Queued | WorkStatus::Running(_) => false,
            WorkStatus::Succeeded(_)
            | WorkStatus::Failed(_)
            | WorkStatus::Cancelled
            | WorkStatus::Interrupted => self.rows.remove(key).is_some(),
        }
    }

    /// Drains and joins the processor, consuming the board and its records.
    ///
    /// # Errors
    /// Returns the panic payload if the processor panicked.
    ///
    /// # Panics
    /// May panic if called from the processor's own thread.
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
    fn duplicate_and_full_rejections_preserve_owned_values_for_retry() {
        #[derive(PartialEq, Eq, PartialOrd, Ord)]
        struct Key(&'static str);
        struct Input(&'static str);

        let (started, running) = mpsc::channel();
        let (release, pause) = mpsc::channel();
        let mut board = JobBoard::start(NonZeroUsize::MIN, move |Input(input), _: &dyn Fn(())| {
            started.send(input).unwrap();
            if input == "active" {
                pause.recv_timeout(TIMEOUT).unwrap();
            }
            Ok::<_, ()>(())
        })
        .unwrap();
        board.submit(Key("first"), Input("active")).unwrap();
        assert_eq!(running.recv_timeout(TIMEOUT).unwrap(), "active");
        let duplicate = board.submit(Key("first"), Input("duplicate")).unwrap_err();
        assert!(matches!(&duplicate, SubmitError::Duplicate(..)));
        assert_eq!(format!("{duplicate:?}"), "job key is already retained");
        let (Key(key), Input(input)) = duplicate.into_parts();
        assert_eq!((key, input), ("first", "duplicate"));

        board.submit(Key("second"), Input("waiting")).unwrap();
        let full = board.submit(Key("third"), Input("retry")).unwrap_err();
        assert!(matches!(&full, SubmitError::Full(..)));
        let (key, input) = full.into_parts();
        assert_eq!((key.0, input.0), ("third", "retry"));
        assert!(board.status(&key).is_none());
        release.send(()).unwrap();
        assert_eq!(running.recv_timeout(TIMEOUT).unwrap(), "waiting");
        board.submit(key, input).unwrap();
        assert_eq!(running.recv_timeout(TIMEOUT).unwrap(), "retry");
        board.shutdown().unwrap();
    }

    #[test]
    fn cancelling_waiting_work_frees_capacity_and_retains_its_key_until_forgotten() {
        let (started, running) = mpsc::channel();
        let (release, pause) = mpsc::channel();
        let mut board = JobBoard::start(NonZeroUsize::MIN, move |input, _: &dyn Fn(())| {
            if input == "active" {
                started.send(()).unwrap();
                pause.recv_timeout(TIMEOUT).unwrap();
            }
            Ok::<_, ()>(input)
        })
        .unwrap();
        board.submit("running", "active").unwrap();
        running.recv_timeout(TIMEOUT).unwrap();
        board.submit("draft", "initial").unwrap();
        assert!(!board.forget(&"draft"));
        assert_eq!(board.cancel(&"running"), None);
        assert_eq!(board.cancel(&"draft"), Some("initial"));
        assert_eq!(board.cancel(&"draft"), None);
        assert_eq!(*board.status(&"draft").unwrap(), WorkStatus::Cancelled);
        let duplicate = board.submit("draft", "revision").unwrap_err();
        assert!(matches!(&duplicate, SubmitError::Duplicate(..)));
        assert!(board.forget(&"draft"));
        assert!(board.status(&"draft").is_none());
        let (key, input) = duplicate.into_parts();
        board.submit(key, input).unwrap();
        assert_eq!(*board.status(&"draft").unwrap(), WorkStatus::Queued);
        release.send(()).unwrap();
        board.shutdown().unwrap();
    }

    #[test]
    fn observations_include_progress_and_terminal_outcomes_in_key_order() {
        let (started, running) = mpsc::channel();
        let (release, pause) = mpsc::channel();
        let mut board =
            JobBoard::start(
                NonZeroUsize::new(3).unwrap(),
                move |input, report| match input {
                    "failure" => Err("rejected"),
                    "hold" => {
                        report(1);
                        started.send(()).unwrap();
                        pause.recv_timeout(TIMEOUT).unwrap();
                        Ok(input)
                    }
                    _ => Ok(input),
                },
            )
            .unwrap();
        board.submit("history-second", "failure").unwrap();
        board.submit("history-first", "done").unwrap();
        board.submit("active", "hold").unwrap();
        running.recv_timeout(TIMEOUT).unwrap();
        let observations: Vec<_> = board.iter().map(|(key, status)| (*key, status)).collect();
        assert_eq!(
            observations,
            [
                ("active", Arc::new(WorkStatus::Running(Some(1)))),
                ("history-first", Arc::new(WorkStatus::Succeeded("done"))),
                ("history-second", Arc::new(WorkStatus::Failed("rejected"))),
            ]
        );
        let finished = board.status(&"history-first").unwrap();
        assert!(!board.forget(&"active"));
        assert!(!board.forget(&"absent"));
        let duplicate = board.submit("history-first", "new").unwrap_err();
        assert!(matches!(&duplicate, SubmitError::Duplicate(..)));
        assert!(board.forget(&"history-first"));
        assert!(board.forget(&"history-second"));
        assert!(board.status(&"history-first").is_none());
        let (key, input) = duplicate.into_parts();
        board.submit(key, input).unwrap();
        assert_eq!(*board.status(&"history-first").unwrap(), WorkStatus::Queued);
        assert_eq!(*finished, WorkStatus::Succeeded("done"));
        release.send(()).unwrap();
        board.shutdown().unwrap();
    }

    #[test]
    fn shutdown_reports_a_processor_panic() {
        let mut board =
            JobBoard::start(NonZeroUsize::MIN, |(), _: &dyn Fn(())| -> Result<(), ()> {
                panic!("processor failed");
            })
            .unwrap();
        board.submit("broken", ()).unwrap();
        assert!(board.shutdown().is_err());
    }
}
