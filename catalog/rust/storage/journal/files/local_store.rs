//! Transactional local byte records backed by a replayable append-only file.

use crate::commit_codec::{decode_commit, encode_commit};
use crate::journal_file::JournalFile;
use crate::mutation::Mutation;
use crate::revisioned_records::RevisionedRecords;
use std::io;
use std::num::NonZeroU32;
use std::path::Path;

/// A local transaction error.
#[derive(Debug)]
pub enum StoreError {
    /// The caller's expected revision differed from the actual revision.
    Conflict {
        /// Supplied optimistic concurrency revision.
        expected: u64,
        /// Current confirmed revision.
        actual: u64,
    },
    /// No next revision is representable.
    RevisionExhausted,
    /// A storage, framing or replay error.
    Io(io::Error),
}

impl std::fmt::Display for StoreError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Conflict { expected, actual } => {
                write!(f, "expected revision {expected}, actual {actual}")
            }
            Self::RevisionExhausted => f.write_str("revision space exhausted"),
            Self::Io(error) => error.fmt(f),
        }
    }
}

impl std::error::Error for StoreError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(error) => Some(error),
            Self::Conflict { .. } | Self::RevisionExhausted => None,
        }
    }
}

impl From<io::Error> for StoreError {
    fn from(error: io::Error) -> Self {
        Self::Io(error)
    }
}

/// A single-writer record store. All mutations in a commit occupy one frame.
///
/// A write is confirmed after successful file content sync; directory durability
/// and power-loss survival depend on the filesystem. Malformed or partial
/// journals fail to open. Readers of a poisoned handle see last confirmed state.
#[derive(Debug)]
pub struct LocalStore {
    state: RevisionedRecords,
    journal: JournalFile,
    max_payload: NonZeroU32,
}

impl LocalStore {
    /// Locks the journal and replays every commit in contiguous revision order.
    ///
    /// # Errors
    ///
    /// Reports file, lock, framing, decoding and revision errors.
    pub fn open(path: &Path, max_frame_bytes: NonZeroU32) -> Result<Self, StoreError> {
        let mut state = RevisionedRecords::default();
        let journal = JournalFile::open(path, max_frame_bytes, |payload| {
            let commit = decode_commit(payload)?;
            state
                .apply(commit.revision(), commit.mutations())
                .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))
        })?;
        Ok(Self {
            state,
            journal,
            max_payload: max_frame_bytes,
        })
    }

    /// Returns the current confirmed revision.
    #[must_use]
    pub const fn revision(&self) -> u64 {
        self.state.revision()
    }

    /// Returns the last confirmed value for a key.
    #[must_use]
    pub fn get(&self, key: &[u8]) -> Option<&[u8]> {
        self.state.records().get(key).map(Vec::as_slice)
    }

    /// Reports whether an I/O failure made the disk outcome uncertain.
    #[must_use]
    pub const fn is_poisoned(&self) -> bool {
        self.journal.is_poisoned()
    }

    /// Appends and applies a nonempty atomic replay unit after a revision check.
    ///
    /// # Errors
    ///
    /// Returns conflicts, exhausted revisions, invalid input and I/O failures.
    /// A poisoned handle rejects further writes; reopen to reconcile.
    pub fn commit(
        &mut self,
        expected_revision: u64,
        mutations: &[Mutation],
    ) -> Result<u64, StoreError> {
        let actual = self.revision();
        if expected_revision != actual {
            return Err(StoreError::Conflict {
                expected: expected_revision,
                actual,
            });
        }
        let revision = actual.checked_add(1).ok_or(StoreError::RevisionExhausted)?;
        let payload = encode_commit(revision, mutations, self.max_payload)?;
        self.journal.append(&payload)?;
        self.state
            .apply(revision, mutations)
            .map_err(io::Error::other)?;
        Ok(revision)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    #[test]
    fn replays_committed_mutations_and_rejects_invalid_commits_and_corruption()
    -> Result<(), StoreError> {
        let path = std::env::temp_dir().join(format!(
            "flatcode-local-store-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        drop(
            std::fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&path)?,
        );
        let max = NonZeroU32::new(64).expect("positive payload limit");
        let mut store = LocalStore::open(&path, max)?;
        assert_eq!(store.revision(), 0);
        let put = Mutation::Put {
            key: b"a".to_vec(),
            value: b"value".to_vec(),
        };
        assert_eq!(store.commit(0, &[put])?, 1);
        assert!(matches!(
            store.commit(0, &[]),
            Err(StoreError::Conflict { actual: 1, .. })
        ));
        assert!(store.commit(1, &[]).is_err());
        assert!(
            store
                .commit(
                    1,
                    &[Mutation::Put {
                        key: vec![2],
                        value: vec![0; 64]
                    }]
                )
                .is_err()
        );
        assert_eq!(store.revision(), 1);
        assert_eq!(store.get(b"a"), Some(b"value".as_slice()));
        assert!(LocalStore::open(&path, max).is_err());
        drop(store);
        let mut store = LocalStore::open(&path, max)?;
        assert_eq!(store.revision(), 1);
        assert_eq!(store.get(b"a"), Some(b"value".as_slice()));
        assert_eq!(
            store.commit(1, &[Mutation::Delete { key: b"a".to_vec() }])?,
            2
        );
        drop(store);
        let store = LocalStore::open(&path, max)?;
        assert_eq!(store.revision(), 2);
        assert_eq!(store.get(b"a"), None);
        drop(store);
        std::fs::OpenOptions::new()
            .append(true)
            .open(&path)?
            .write_all(b"F")?;
        assert!(LocalStore::open(&path, max).is_err());
        std::fs::remove_file(path)?;
        Ok(())
    }
}
