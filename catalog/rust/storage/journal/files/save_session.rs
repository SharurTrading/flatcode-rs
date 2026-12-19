//! Single-writer background commits for a caller-owned draft.

pub use crate::local_store::{LocalStore, StoreError};
pub use crate::mutation::Mutation;
use crate::tracked_worker::{TrackedWorker, WorkHandle, WorkStatus};
use std::{io, num::NonZeroUsize, sync::Arc};

/// The current draft relative to the last submission.
#[derive(Debug, Clone)]
pub enum SaveStatus {
    /// No reported edits since this confirmed revision.
    Clean(u64),
    /// Edits outside the last submission.
    Modified,
    /// A batch is outstanding. Editing remains possible.
    Saving,
    /// Keep the draft and inspect the commit error.
    Failed(Arc<StoreError>),
    /// The file write or sync failed. Reopen before attempting another save.
    Uncertain(Arc<StoreError>),
    /// The processor stopped unexpectedly. Reopen to reconcile.
    Interrupted,
}

struct CommitFailure {
    error: Arc<StoreError>,
    uncertain: bool,
}

type Writer = TrackedWorker<Vec<Mutation>, (), u64, CommitFailure>;

enum DraftProgress {
    Opened(u64),
    Modified,
    Submitted {
        handle: WorkHandle<(), u64, CommitFailure>,
        edited_since: bool,
    },
    Interrupted,
}

impl DraftProgress {
    fn status(&self) -> SaveStatus {
        let (handle, edited_since) = match self {
            Self::Opened(revision) => return SaveStatus::Clean(*revision),
            Self::Modified => return SaveStatus::Modified,
            Self::Interrupted => return SaveStatus::Interrupted,
            Self::Submitted {
                handle,
                edited_since,
            } => (handle, *edited_since),
        };
        match handle.status().as_ref() {
            WorkStatus::Succeeded(_) if edited_since => SaveStatus::Modified,
            WorkStatus::Succeeded(revision) => SaveStatus::Clean(*revision),
            WorkStatus::Queued | WorkStatus::Running(_) => SaveStatus::Saving,
            WorkStatus::Failed(failure) if failure.uncertain => {
                SaveStatus::Uncertain(Arc::clone(&failure.error))
            }
            WorkStatus::Failed(failure) => SaveStatus::Failed(Arc::clone(&failure.error)),
            WorkStatus::Cancelled | WorkStatus::Interrupted => SaveStatus::Interrupted,
        }
    }
}

/// Owns a locked journal on a dedicated thread. Only one batch can be outstanding.
/// Dropping detaches the worker. Use finish to observe the result and release the lock.
pub struct SaveSession {
    worker: Writer,
    progress: DraftProgress,
}

impl SaveSession {
    /// Move a freshly opened store here after reading the initial draft.
    ///
    /// # Errors
    /// Returns the thread startup error and releases the store on failure.
    pub fn start(mut store: LocalStore) -> io::Result<Self> {
        let revision = store.revision();
        let worker = TrackedWorker::start(NonZeroUsize::MIN, move |changes: Vec<Mutation>, _| {
            store
                .commit(store.revision(), &changes)
                .map_err(|error| CommitFailure {
                    error: Arc::new(error),
                    uncertain: store.is_poisoned(),
                })
        })?;
        Ok(Self::with_worker(revision, worker))
    }

    fn with_worker(opened_at: u64, worker: Writer) -> Self {
        Self {
            worker,
            progress: DraftProgress::Opened(opened_at),
        }
    }

    /// Report every edit, including edits made during a commit.
    pub fn changed(&mut self) {
        match self.status() {
            SaveStatus::Saving => {
                if let DraftProgress::Submitted { edited_since, .. } = &mut self.progress {
                    *edited_since = true;
                }
            }
            SaveStatus::Clean(_) | SaveStatus::Failed(_) => self.progress = DraftProgress::Modified,
            SaveStatus::Uncertain(_) | SaveStatus::Interrupted | SaveStatus::Modified => {}
        }
    }

    /// Observe without waiting for file I/O. An edit clears a rejected draft error.
    #[must_use]
    pub fn status(&self) -> SaveStatus {
        self.progress.status()
    }

    /// Submit a complete batch after an edit or a failure. Keep the draft until
    /// confirmation. Reopen after uncertain I/O as poisoned stores reject writes.
    ///
    /// # Errors
    /// Returns the batch intact when clean, busy, uncertain or stopped.
    pub fn try_save(&mut self, changes: Vec<Mutation>) -> Result<(), Vec<Mutation>> {
        if !matches!(self.status(), SaveStatus::Modified | SaveStatus::Failed(_)) {
            return Err(changes);
        }
        match self.worker.try_submit(changes) {
            Ok(handle) => {
                self.progress = DraftProgress::Submitted {
                    handle,
                    edited_since: false,
                };
                Ok(())
            }
            Err(error) => {
                self.progress = DraftProgress::Interrupted;
                Err(error.into_item())
            }
        }
    }

    /// Join off the UI thread. Unsubmitted edits stay modified. Never initiates a save.
    #[must_use]
    pub fn finish(self) -> SaveStatus {
        if self.worker.shutdown().is_err() {
            return SaveStatus::Interrupted;
        }
        self.progress.status()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{num::NonZeroU32, sync::mpsc, time::Duration};

    const TIMEOUT: Duration = Duration::from_secs(5);

    fn title(value: &str) -> Vec<Mutation> {
        vec![Mutation::Put {
            key: b"title".to_vec(),
            value: value.as_bytes().to_vec(),
        }]
    }

    fn settled(session: &SaveSession) -> SaveStatus {
        for _ in 0..5000 {
            let status = session.status();
            if !matches!(status, SaveStatus::Saving) {
                return status;
            }
            std::thread::sleep(Duration::from_millis(1));
        }
        panic!("commit did not settle")
    }

    #[test]
    fn edits_during_a_blocked_commit_survive_its_confirmation() {
        let (release, gate) = mpsc::channel();
        let worker = TrackedWorker::start(NonZeroUsize::MIN, move |changes, _| {
            assert_eq!(changes, title("Draft"));
            gate.recv_timeout(TIMEOUT).unwrap();
            Ok(8)
        })
        .unwrap();
        let mut session = SaveSession::with_worker(7, worker);
        assert_eq!(session.try_save(title("Draft")), Err(title("Draft")));
        session.changed();
        session.try_save(title("Draft")).unwrap();
        session.changed();
        assert!(matches!(session.status(), SaveStatus::Saving));
        assert_eq!(session.try_save(title("Revised")), Err(title("Revised")));
        release.send(()).unwrap();
        assert!(matches!(session.finish(), SaveStatus::Modified));
    }

    #[test]
    fn a_rejected_batch_can_be_corrected_and_reopened_at_the_next_revision() {
        let path = std::env::temp_dir().join(format!(
            "flatcode-session-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        std::fs::File::create_new(&path).unwrap();
        let limit = NonZeroU32::new(128).unwrap();
        let open = || LocalStore::open(&path, limit).unwrap();
        let mut session = SaveSession::start(open()).unwrap();
        session.changed();
        session.try_save(title("First")).unwrap();
        assert!(matches!(settled(&session), SaveStatus::Clean(1)));
        session.changed();
        session.try_save(title(&"x".repeat(256))).unwrap();
        assert!(matches!(settled(&session), SaveStatus::Failed(_)));
        session.changed();
        assert!(matches!(session.status(), SaveStatus::Modified));
        session.try_save(title("Final")).unwrap();
        assert!(matches!(session.finish(), SaveStatus::Clean(2)));
        let store = open();
        assert_eq!(store.get(b"title"), Some(b"Final".as_slice()));
        assert!(matches!(
            SaveSession::start(store).unwrap().finish(),
            SaveStatus::Clean(2)
        ));
        std::fs::remove_file(path).unwrap();
    }

    #[test]
    fn uncertain_writes_require_reopening_even_after_more_edits() {
        let worker = TrackedWorker::start(NonZeroUsize::MIN, |_, _| {
            Err(CommitFailure {
                error: Arc::new(io::Error::other("sync failed").into()),
                uncertain: true,
            })
        })
        .unwrap();
        let mut session = SaveSession::with_worker(0, worker);
        session.changed();
        session.try_save(title("First")).unwrap();
        assert!(matches!(settled(&session), SaveStatus::Uncertain(_)));
        session.changed();
        assert_eq!(session.try_save(title("Retry")), Err(title("Retry")));
        assert!(matches!(session.finish(), SaveStatus::Uncertain(_)));
    }

    #[test]
    fn an_interrupted_commit_cannot_report_a_clean_close() {
        let worker =
            TrackedWorker::start(NonZeroUsize::MIN, |_, _| panic!("processor stopped")).unwrap();
        let mut session = SaveSession::with_worker(0, worker);
        session.changed();
        session.try_save(title("Draft")).unwrap();
        assert!(matches!(session.finish(), SaveStatus::Interrupted));
    }
}
