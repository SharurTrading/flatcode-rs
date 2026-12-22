//! A transactional repository made durable by journaling committed changes.

pub use crate::durable_journal::DurableJournal;
use crate::durable_journal::read_journal;
pub use crate::repository::{RecordChange, Repository};
use std::hash::Hash;
use std::io;
use std::num::NonZeroU32;
use std::path::Path;

/// Change-feed entries drained to the journal per read batch.
const DRAIN_BATCH: usize = 64;

/// A [`Repository`] whose committed changes are appended to a durable journal.
///
/// Every mutation delegates to the repository. Outside a transaction,
/// published changes are drained from the feed and journaled per call.
/// Inside a transaction, [`DurableRepository::commit`] encodes the full
/// staged change sequence before publishing it to the bounded feed, so
/// feed eviction cannot lose changes. Both paths append the encoded
/// records and synchronize with one [`DurableJournal::commit`]. A rollback
/// journals nothing.
///
/// Opening replays the journal's valid prefix into a fresh repository
/// before appending resumes. Replay goes through the repository's own
/// `insert` and `remove`, so after recovery the change feed contains
/// the replayed history; with a bounded feed capacity the oldest
/// replayed changes may already be evicted, and a late subscriber
/// cannot assume it can read from sequence zero.
///
/// The durability protocol is deliberately explicit about its weak
/// point: the in-memory map cannot be rolled back when a journal write
/// fails. A method that returns `Err` has applied the change in memory
/// but not durably. The caller should drop the handle and reopen,
/// which truncates any torn tail and rebuilds memory from the journal
/// truth. Transaction-state mistakes (double `begin`, `commit` with no
/// transaction) are reported as `InvalidInput` and change nothing.
pub struct DurableRepository<K, V> {
    repo: Repository<K, V>,
    journal: DurableJournal,
    /// Feed sequence of the newest change appended to the journal.
    feed_cursor: u64,
    encode: fn(&RecordChange<K, V>) -> Vec<u8>,
    decode: fn(&[u8]) -> Option<RecordChange<K, V>>,
}

impl<K: Eq + Hash + Clone, V: Clone> DurableRepository<K, V> {
    /// Open the repository at the journal `path`, recovering its state.
    ///
    /// The journal is scanned first and each recovered record decoded
    /// and replayed; only then is the journal opened for appends,
    /// which truncates any torn tail past the replayed prefix.
    ///
    /// # Errors
    /// Reports a zero `feed_capacity` as `InvalidInput`, a recovered
    /// record that `decode` rejects as `InvalidData`, and propagates
    /// journal read and open failures. A missing journal file opens
    /// as an empty repository.
    pub fn open(
        path: &Path,
        max_payload: NonZeroU32,
        feed_capacity: usize,
        encode: fn(&RecordChange<K, V>) -> Vec<u8>,
        decode: fn(&[u8]) -> Option<RecordChange<K, V>>,
    ) -> io::Result<Self> {
        let mut repo = Repository::new(feed_capacity).map_err(|_| {
            io::Error::new(
                io::ErrorKind::InvalidInput,
                "feed capacity must be positive",
            )
        })?;
        if path.try_exists()? {
            let scan = read_journal(path, max_payload)?;
            for payload in &scan.records {
                let change = decode(payload).ok_or_else(|| {
                    io::Error::new(io::ErrorKind::InvalidData, "journal record decode failed")
                })?;
                match change {
                    RecordChange::Inserted { key, value } => {
                        repo.insert(key, value);
                    }
                    RecordChange::Updated { key, new, .. } => {
                        repo.insert(key, new);
                    }
                    RecordChange::Deleted { key, .. } => {
                        repo.remove(&key);
                    }
                }
            }
        }
        let feed_cursor = repo.changes().latest_sequence();
        let journal = DurableJournal::open(path, max_payload)?;
        Ok(Self {
            repo,
            journal,
            feed_cursor,
            encode,
            decode,
        })
    }

    /// Insert a value and return the previous visible value, if any.
    ///
    /// Outside a transaction the change is journaled and synchronized
    /// before returning.
    ///
    /// # Errors
    /// Propagates journal failures; on `Err` the value is in memory
    /// but not durable, and the caller should reopen (see the type
    /// documentation).
    pub fn insert(&mut self, key: K, value: V) -> io::Result<Option<V>> {
        let previous = self.repo.insert(key, value);
        self.journal_committed()?;
        Ok(previous)
    }

    /// Remove a key and return its visible value, if it was present.
    ///
    /// An absent key publishes and journals nothing.
    ///
    /// # Errors
    /// Propagates journal failures, with the same reopen protocol as
    /// [`DurableRepository::insert`].
    pub fn remove(&mut self, key: &K) -> io::Result<Option<V>> {
        let removed = self.repo.remove(key);
        self.journal_committed()?;
        Ok(removed)
    }

    /// Open a transaction; mutations are staged and journaled only on commit.
    ///
    /// # Errors
    /// Returns `InvalidInput` when a transaction is already open.
    pub fn begin(&mut self) -> io::Result<()> {
        self.repo
            .begin()
            .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "already in a transaction"))
    }

    /// Commit the transaction, then journal and synchronize its changes.
    ///
    /// # Errors
    /// Returns `InvalidInput` when no transaction is open. A journal
    /// failure leaves the transaction committed in memory but not
    /// durable; reopen to reconcile. An outstanding unpublished journal
    /// record from an earlier failure prevents commit.
    pub fn commit(&mut self) -> io::Result<()> {
        if self.feed_cursor != self.repo.changes().latest_sequence() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "journal is behind the repository; reopen before committing",
            ));
        }
        let payloads: Vec<Vec<u8>> = self.repo.staged_changes().iter().map(self.encode).collect();
        self.repo
            .commit()
            .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "no transaction open"))?;
        for payload in payloads {
            self.journal.append(&payload)?;
            self.feed_cursor = self.feed_cursor.saturating_add(1);
        }
        self.journal.commit()
    }

    /// Discard the transaction; nothing it staged is journaled.
    ///
    /// # Errors
    /// Returns `InvalidInput` when no transaction is open.
    pub fn rollback(&mut self) -> io::Result<()> {
        self.repo
            .rollback()
            .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "no transaction open"))
    }

    /// Read the working copy in a transaction, else committed state.
    #[must_use]
    pub fn get(&self, key: &K) -> Option<&V> {
        self.repo.get(key)
    }

    /// Return the number of records in the active view.
    #[must_use]
    pub fn len(&self) -> usize {
        self.repo.len()
    }

    /// Return whether the active view holds no records.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.repo.is_empty()
    }

    /// Return whether a transaction is open.
    #[must_use]
    pub fn in_transaction(&self) -> bool {
        self.repo.in_transaction()
    }

    /// Borrow the wrapped in-memory repository.
    #[must_use]
    pub const fn repo(&self) -> &Repository<K, V> {
        &self.repo
    }

    /// Borrow the journal changes are appended to.
    #[must_use]
    pub const fn journal(&self) -> &DurableJournal {
        &self.journal
    }

    /// Return the feed sequence of the newest journaled change.
    #[must_use]
    pub const fn feed_cursor(&self) -> u64 {
        self.feed_cursor
    }

    /// Return the record decoder given at open, for tooling over the journal.
    #[must_use]
    pub const fn decode(&self) -> fn(&[u8]) -> Option<RecordChange<K, V>> {
        self.decode
    }

    /// Append every change published since the cursor, then synchronize.
    ///
    /// A no-op inside a transaction, whose changes are still staged.
    fn journal_committed(&mut self) -> io::Result<()> {
        if self.repo.in_transaction() {
            return Ok(());
        }
        loop {
            let batch = self
                .repo
                .changes()
                .read_since(self.feed_cursor, DRAIN_BATCH);
            if batch.lagged() {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidData,
                    "journal cursor lagged behind the change feed; reopen the repository",
                ));
            }
            for &(sequence, change) in batch.entries() {
                self.journal.append(&(self.encode)(change))?;
                self.feed_cursor = sequence;
            }
            if batch.entries().len() < DRAIN_BATCH {
                break;
            }
        }
        self.journal.commit()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    type Change = RecordChange<String, i64>;

    fn encode(change: &Change) -> Vec<u8> {
        fn record(tag: u8, key: &str, values: &[i64]) -> Vec<u8> {
            let mut bytes = vec![tag];
            bytes.extend_from_slice(key.as_bytes());
            bytes.push(0);
            for value in values {
                bytes.extend_from_slice(&value.to_le_bytes());
            }
            bytes
        }
        match change {
            RecordChange::Inserted { key, value } => record(b'I', key, &[*value]),
            RecordChange::Updated { key, old, new } => record(b'U', key, &[*old, *new]),
            RecordChange::Deleted { key, old } => record(b'D', key, &[*old]),
        }
    }

    fn decode(bytes: &[u8]) -> Option<Change> {
        let (tag, rest) = bytes.split_first()?;
        let split = rest.iter().position(|byte| *byte == 0)?;
        let key = String::from_utf8(rest.get(..split)?.to_vec()).ok()?;
        let values = rest.get(split.saturating_add(1)..)?;
        let value = |index: usize| -> Option<i64> {
            let start = index.saturating_mul(8);
            let chunk: [u8; 8] = values
                .get(start..start.saturating_add(8))?
                .try_into()
                .ok()?;
            Some(i64::from_le_bytes(chunk))
        };
        match tag {
            b'I' => Some(RecordChange::Inserted {
                key,
                value: value(0)?,
            }),
            b'U' => Some(RecordChange::Updated {
                key,
                old: value(0)?,
                new: value(1)?,
            }),
            b'D' => Some(RecordChange::Deleted {
                key,
                old: value(0)?,
            }),
            _ => None,
        }
    }

    fn limit() -> NonZeroU32 {
        NonZeroU32::new(256).expect("positive payload limit")
    }

    fn open(path: &Path) -> io::Result<DurableRepository<String, i64>> {
        DurableRepository::open(path, limit(), 64, encode, decode)
    }

    #[test]
    fn writes_survive_reopen_with_state_equal() -> io::Result<()> {
        let path = temp_path("survive");
        let mut repo = open(&path)?;
        repo.insert("a".to_owned(), 1)?;
        repo.insert("b".to_owned(), 2)?;
        repo.insert("a".to_owned(), 3)?;
        repo.remove(&"b".to_owned())?;
        drop(repo);
        let repo = open(&path)?;
        assert_eq!(repo.get(&"a".to_owned()), Some(&3));
        assert_eq!(repo.get(&"b".to_owned()), None);
        assert_eq!(repo.len(), 1);
        std::fs::remove_file(path)
    }

    #[test]
    fn transaction_rollback_journals_nothing() -> io::Result<()> {
        let path = temp_path("rollback");
        let mut repo = open(&path)?;
        repo.insert("a".to_owned(), 1)?;
        let journal_len = repo.journal().len_bytes();
        repo.begin()?;
        repo.insert("a".to_owned(), 9)?;
        repo.insert("c".to_owned(), 3)?;
        repo.rollback()?;
        assert_eq!(repo.journal().len_bytes(), journal_len);
        drop(repo);
        let repo = open(&path)?;
        assert_eq!(repo.get(&"a".to_owned()), Some(&1));
        assert_eq!(repo.get(&"c".to_owned()), None);
        std::fs::remove_file(path)
    }

    #[test]
    fn transaction_changes_journal_at_commit() -> io::Result<()> {
        let path = temp_path("commit");
        let mut repo = open(&path)?;
        repo.begin()?;
        repo.insert("x".to_owned(), 1)?;
        assert_eq!(repo.journal().len_bytes(), 0);
        repo.commit()?;
        assert!(repo.journal().len_bytes() > 0);
        drop(repo);
        let repo = open(&path)?;
        assert_eq!(repo.get(&"x".to_owned()), Some(&1));
        std::fs::remove_file(path)
    }

    #[test]
    fn transaction_preserves_every_change_when_feed_evicts_entries() -> io::Result<()> {
        let path = temp_path("commit-small-feed");
        let mut repo = DurableRepository::open(&path, limit(), 1, encode, decode)?;
        repo.begin()?;
        repo.insert("first".to_owned(), 1)?;
        repo.insert("second".to_owned(), 2)?;
        repo.insert("first".to_owned(), 3)?;
        assert_eq!(repo.journal().len_bytes(), 0);
        repo.commit()?;
        assert_eq!(repo.feed_cursor(), 3);
        assert_eq!(repo.repo().changes().len(), 1);
        assert!(repo.repo().changes().read_since(0, 3).lagged());
        drop(repo);

        let changes: Vec<_> = read_journal(&path, limit())?
            .records
            .iter()
            .map(|payload| decode(payload).expect("recoverable encoded change"))
            .collect();
        assert_eq!(
            changes,
            [
                RecordChange::Inserted {
                    key: "first".to_owned(),
                    value: 1
                },
                RecordChange::Inserted {
                    key: "second".to_owned(),
                    value: 2
                },
                RecordChange::Updated {
                    key: "first".to_owned(),
                    old: 1,
                    new: 3
                },
            ]
        );
        let mut repo = DurableRepository::open(&path, limit(), 1, encode, decode)?;
        assert_eq!(repo.get(&"first".to_owned()), Some(&3));
        assert_eq!(repo.get(&"second".to_owned()), Some(&2));
        assert_eq!(repo.feed_cursor(), 3);
        repo.remove(&"second".to_owned())?;
        drop(repo);
        let repo = open(&path)?;
        assert_eq!(repo.get(&"first".to_owned()), Some(&3));
        assert_eq!(repo.get(&"second".to_owned()), None);
        std::fs::remove_file(path)
    }

    #[test]
    fn outstanding_failed_append_blocks_transaction_commit() -> io::Result<()> {
        let path = temp_path("outstanding-failed-append");
        let small_limit = NonZeroU32::new(12).expect("positive payload limit");
        let mut repo = DurableRepository::open(&path, small_limit, 1, encode, decode)?;
        assert_eq!(
            repo.insert("oversized".to_owned(), 1).unwrap_err().kind(),
            io::ErrorKind::InvalidInput
        );
        repo.begin()?;
        repo.insert("a".to_owned(), 2)?;
        assert_eq!(
            repo.commit().unwrap_err().kind(),
            io::ErrorKind::InvalidData
        );
        assert!(repo.in_transaction());
        assert_eq!(repo.journal().len_bytes(), 0);
        drop(repo);
        std::fs::remove_file(path)
    }

    #[test]
    fn torn_tail_recovers_to_the_last_committed_change() -> io::Result<()> {
        use std::io::Write as _;
        let path = temp_path("torn");
        let mut repo = open(&path)?;
        repo.insert("keep".to_owned(), 7)?;
        drop(repo);
        std::fs::OpenOptions::new()
            .append(true)
            .open(&path)?
            .write_all(b"FL01torn")?;
        let mut repo = open(&path)?;
        assert_eq!(repo.get(&"keep".to_owned()), Some(&7));
        repo.insert("next".to_owned(), 8)?;
        drop(repo);
        let repo = open(&path)?;
        assert_eq!(repo.get(&"keep".to_owned()), Some(&7));
        assert_eq!(repo.get(&"next".to_owned()), Some(&8));
        std::fs::remove_file(path)
    }

    #[test]
    fn undecodable_journal_record_fails_open() -> io::Result<()> {
        let path = temp_path("undecodable");
        let mut journal = DurableJournal::open(&path, limit())?;
        journal.append(b"garbage-record")?;
        journal.commit()?;
        drop(journal);
        let error = open(&path).err().expect("undecodable record rejected");
        assert_eq!(error.kind(), io::ErrorKind::InvalidData);
        std::fs::remove_file(path)
    }

    #[test]
    fn transaction_state_mistakes_are_invalid_input() -> io::Result<()> {
        let path = temp_path("tx-state");
        let mut repo = open(&path)?;
        assert_eq!(
            repo.commit().unwrap_err().kind(),
            io::ErrorKind::InvalidInput
        );
        assert_eq!(
            repo.rollback().unwrap_err().kind(),
            io::ErrorKind::InvalidInput
        );
        repo.begin()?;
        assert!(repo.in_transaction());
        assert_eq!(
            repo.begin().unwrap_err().kind(),
            io::ErrorKind::InvalidInput
        );
        repo.rollback()?;
        assert!(!repo.in_transaction());
        assert!(repo.is_empty());
        drop(repo);
        std::fs::remove_file(path)
    }

    #[test]
    fn zero_feed_capacity_is_invalid_input() -> io::Result<()> {
        let path = temp_path("capacity");
        let error = DurableRepository::<String, i64>::open(&path, limit(), 0, encode, decode)
            .err()
            .expect("zero capacity rejected");
        assert_eq!(error.kind(), io::ErrorKind::InvalidInput);
        assert!(!path.try_exists()?);
        Ok(())
    }

    #[test]
    fn recovery_replays_history_into_the_feed() -> io::Result<()> {
        let path = temp_path("feed");
        let mut repo = open(&path)?;
        repo.insert("a".to_owned(), 1)?;
        repo.insert("a".to_owned(), 2)?;
        drop(repo);
        let repo = open(&path)?;
        assert_eq!(repo.feed_cursor(), 2);
        assert_eq!(repo.repo().changes().latest_sequence(), 2);
        assert_eq!(repo.decode()(b"junk"), None);
        std::fs::remove_file(path)
    }

    fn temp_path(test_name: &str) -> PathBuf {
        std::env::temp_dir().join(format!(
            "flatcode-durable-repository-{}-{:?}-{test_name}",
            std::process::id(),
            std::thread::current().id()
        ))
    }
}
