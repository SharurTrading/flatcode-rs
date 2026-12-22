//! A crash-tolerant file journal: appends are batched, durability is explicit.

use crate::journal_recovery_scan::recover_valid_prefix;
pub use crate::journal_recovery_scan::{RecoveryScan, RecoveryStop};
use crate::record_frame::record_frame;
use std::fs::{File, OpenOptions};
use std::io::{self, Read, Seek, SeekFrom, Write};
use std::num::NonZeroU32;
use std::path::Path;

/// An append-only journal file that trims a torn tail when it is opened.
///
/// Records use the versioned, checksummed journal frame format.
/// [`DurableJournal::append`] only writes bytes to the file; call
/// [`DurableJournal::commit`] at the points that must survive a crash, which
/// batches the expensive synchronization over many appends. Uncommitted or
/// partially written frames show up after a crash as a torn tail, which the
/// next open truncates back to the valid prefix instead of refusing to start.
///
/// Opening is for append continuation: it counts the recovered records (see
/// [`DurableJournal::recovered_records`]) but does not retain their payloads.
/// Read them back with [`read_journal`] before or after opening. File-content
/// synchronization does not by itself establish directory durability, and all
/// writers of one journal path must cooperate; this handle takes no lock.
#[derive(Debug)]
pub struct DurableJournal {
    file: File,
    max_payload: NonZeroU32,
    valid_len: u64,
    recovered_records: usize,
}

impl DurableJournal {
    /// Opens or creates the journal at `path`, truncating any torn tail.
    ///
    /// The file is scanned for its valid frame prefix: when a truncated or
    /// corrupt tail follows that prefix, the file is cut
    /// back to the end of that prefix and appending continues there. A valid
    /// frame exceeding the requested payload limit is a configuration error,
    /// so the existing file is left intact.
    ///
    /// # Errors
    ///
    /// Reports file creation, read, truncation and seek failures, or
    /// `InvalidInput` when the new limit excludes a valid existing frame.
    pub fn open(path: &Path, max_payload: NonZeroU32) -> io::Result<Self> {
        let mut file = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(path)?;
        let mut bytes = Vec::new();
        file.read_to_end(&mut bytes)?;
        let scan = recover_valid_prefix(&bytes, max_payload);
        let recovered_records = scan.records.len();
        let valid_len = u64::try_from(scan.valid_bytes).unwrap_or(u64::MAX);
        if matches!(scan.stop, RecoveryStop::Corrupt { .. }) {
            let tail = &bytes[scan.valid_bytes..];
            // A second scan is bounded by the bytes actually present, not the corrupt length.
            let available = u32::try_from(tail.len()).unwrap_or(u32::MAX);
            if let Some(wider_limit) = NonZeroU32::new(available)
                && wider_limit > max_payload
                && !recover_valid_prefix(tail, wider_limit).records.is_empty()
            {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    "existing journal record exceeds payload limit",
                ));
            }
        }
        if scan.stop != RecoveryStop::CleanEnd || scan.valid_bytes < bytes.len() {
            file.set_len(valid_len)?;
        }
        file.seek(SeekFrom::Start(valid_len))?;
        Ok(Self {
            file,
            max_payload,
            valid_len,
            recovered_records,
        })
    }

    /// Appends one framed record without synchronizing the file.
    ///
    /// The record is readable after a reopen once written, but it is only as
    /// durable as the operating system allows until [`DurableJournal::commit`]
    /// succeeds. A failed append may leave a partial frame behind; reopening
    /// truncates it.
    ///
    /// # Errors
    ///
    /// Rejects payloads above the open limit before writing, and propagates
    /// write failures.
    pub fn append(&mut self, payload: &[u8]) -> io::Result<()> {
        let frame = record_frame(payload, self.max_payload)?;
        self.file.write_all(&frame)?;
        self.valid_len = self
            .valid_len
            .saturating_add(u64::try_from(frame.len()).unwrap_or(u64::MAX));
        Ok(())
    }

    /// Flushes and synchronizes everything appended so far.
    ///
    /// # Errors
    ///
    /// Propagates flush and `sync_all` failures; after such a failure the
    /// on-disk outcome is uncertain and reopening is the way to reconcile.
    pub fn commit(&mut self) -> io::Result<()> {
        self.file.flush()?;
        self.file.sync_all()
    }

    /// Returns the journal's current length in bytes, frames included.
    #[must_use]
    pub const fn len_bytes(&self) -> u64 {
        self.valid_len
    }

    /// Returns whether the journal holds no bytes.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.valid_len == 0
    }

    /// Returns how many valid records the open that created this handle found.
    #[must_use]
    pub const fn recovered_records(&self) -> usize {
        self.recovered_records
    }

    /// Returns the payload limit records are framed under.
    #[must_use]
    pub const fn max_payload(&self) -> NonZeroU32 {
        self.max_payload
    }
}

/// Scans the journal file at `path` and returns its recovered valid prefix.
///
/// # Errors
///
/// Reports failures to read the file. Frame-level problems do not error;
/// they end the scan and are described by [`RecoveryScan::stop`].
pub fn read_journal(path: &Path, max_payload: NonZeroU32) -> io::Result<RecoveryScan> {
    let bytes = std::fs::read(path)?;
    Ok(recover_valid_prefix(&bytes, max_payload))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn open_creates_a_missing_journal_and_commit_persists_appends() -> io::Result<()> {
        let path = temp_path("create-commit");
        let mut journal = DurableJournal::open(&path, limit())?;
        assert!(journal.is_empty());
        assert_eq!(journal.recovered_records(), 0);
        assert_eq!(journal.max_payload(), limit());
        journal.append(b"first")?;
        journal.append(b"")?;
        journal.commit()?;
        assert_eq!(journal.len_bytes(), 29);
        drop(journal);
        let scan = read_journal(&path, limit())?;
        assert_eq!(scan.records, [b"first".to_vec(), Vec::new()]);
        assert_eq!(scan.stop, RecoveryStop::CleanEnd);
        assert_eq!(scan.valid_bytes, 29);
        std::fs::remove_file(path)
    }

    #[test]
    fn reopen_counts_recovered_records_and_continues_appending() -> io::Result<()> {
        let path = temp_path("reopen");
        let mut journal = DurableJournal::open(&path, limit())?;
        journal.append(b"a")?;
        drop(journal);
        let mut journal = DurableJournal::open(&path, limit())?;
        assert_eq!(journal.recovered_records(), 1);
        assert_eq!(journal.len_bytes(), 13);
        journal.append(b"b")?;
        journal.commit()?;
        drop(journal);
        assert_eq!(
            read_journal(&path, limit())?.records,
            [b"a".to_vec(), b"b".to_vec()]
        );
        std::fs::remove_file(path)
    }

    #[test]
    fn torn_tail_is_truncated_on_open_before_new_appends() -> io::Result<()> {
        let path = temp_path("torn-tail");
        let mut journal = DurableJournal::open(&path, limit())?;
        journal.append(b"keep")?;
        journal.commit()?;
        let valid_len = journal.len_bytes();
        drop(journal);
        OpenOptions::new()
            .append(true)
            .open(&path)?
            .write_all(b"FL01partial")?;
        let torn = read_journal(&path, limit())?;
        assert!(matches!(
            torn.stop,
            RecoveryStop::Truncated { .. } | RecoveryStop::Corrupt { .. }
        ));
        let mut journal = DurableJournal::open(&path, limit())?;
        assert_eq!(journal.recovered_records(), 1);
        assert_eq!(journal.len_bytes(), valid_len);
        journal.append(b"next")?;
        journal.commit()?;
        drop(journal);
        assert_eq!(
            read_journal(&path, limit())?.records,
            [b"keep".to_vec(), b"next".to_vec()]
        );
        std::fs::remove_file(path)
    }

    #[test]
    fn garbage_file_recovers_as_empty_and_is_truncated_to_zero() -> io::Result<()> {
        let path = temp_path("garbage");
        std::fs::write(&path, b"not a journal at all")?;
        let mut journal = DurableJournal::open(&path, limit())?;
        assert_eq!(journal.recovered_records(), 0);
        assert_eq!(journal.len_bytes(), 0);
        assert!(journal.is_empty());
        journal.append(b"fresh")?;
        journal.commit()?;
        drop(journal);
        assert_eq!(read_journal(&path, limit())?.records, [b"fresh".to_vec()]);
        std::fs::remove_file(path)
    }

    #[test]
    fn oversized_append_is_rejected_without_growing_the_journal() -> io::Result<()> {
        let path = temp_path("oversized");
        let small = NonZeroU32::new(3).expect("positive payload limit");
        let mut journal = DurableJournal::open(&path, small)?;
        let error = journal.append(b"abcd").unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::InvalidInput);
        assert_eq!(journal.len_bytes(), 0);
        journal.append(b"abc")?;
        assert_eq!(journal.len_bytes(), 15);
        drop(journal);
        std::fs::remove_file(path)
    }

    #[test]
    fn reopening_with_smaller_limit_preserves_valid_records() -> io::Result<()> {
        let path = temp_path("smaller-reopen-limit");
        let original_limit = NonZeroU32::new(4).expect("positive payload limit");
        let smaller_limit = NonZeroU32::new(3).expect("positive payload limit");
        let mut journal = DurableJournal::open(&path, original_limit)?;
        journal.append(b"abcd")?;
        journal.commit()?;
        drop(journal);
        let original = std::fs::read(&path)?;
        assert_eq!(
            DurableJournal::open(&path, smaller_limit)
                .unwrap_err()
                .kind(),
            io::ErrorKind::InvalidInput
        );
        assert_eq!(std::fs::read(&path)?, original);
        let journal = DurableJournal::open(&path, original_limit)?;
        assert_eq!(journal.recovered_records(), 1);
        drop(journal);
        assert_eq!(
            read_journal(&path, original_limit)?.records,
            [b"abcd".to_vec()]
        );
        std::fs::remove_file(path)
    }

    #[test]
    fn a_smaller_limit_preserves_valid_oversized_records_after_a_prefix() -> io::Result<()> {
        let path = temp_path("smaller-limit-after-prefix");
        let smaller_limit = NonZeroU32::new(3).expect("positive payload limit");
        let mut journal = DurableJournal::open(&path, limit())?;
        journal.append(b"ok")?;
        journal.append(b"abcd")?;
        journal.commit()?;
        drop(journal);
        let original = std::fs::read(&path)?;
        assert_eq!(
            DurableJournal::open(&path, smaller_limit)
                .unwrap_err()
                .kind(),
            io::ErrorKind::InvalidInput
        );
        assert_eq!(std::fs::read(&path)?, original);
        let journal = DurableJournal::open(&path, limit())?;
        assert_eq!(journal.recovered_records(), 2);
        drop(journal);
        std::fs::remove_file(path)
    }

    #[test]
    fn incomplete_oversized_tail_is_still_truncated() -> io::Result<()> {
        let path = temp_path("oversized-torn-tail");
        let smaller_limit = NonZeroU32::new(3).expect("positive payload limit");
        let mut journal = DurableJournal::open(&path, limit())?;
        journal.append(b"ok")?;
        journal.commit()?;
        let valid_len = journal.len_bytes();
        drop(journal);
        let mut tail = record_frame(b"abcd", limit())?;
        tail.pop();
        OpenOptions::new()
            .append(true)
            .open(&path)?
            .write_all(&tail)?;
        let journal = DurableJournal::open(&path, smaller_limit)?;
        assert_eq!(journal.recovered_records(), 1);
        assert_eq!(journal.len_bytes(), valid_len);
        drop(journal);
        assert_eq!(
            read_journal(&path, smaller_limit)?.records,
            [b"ok".to_vec()]
        );
        std::fs::remove_file(path)
    }

    #[test]
    fn read_journal_reports_the_stop_reason_for_a_corrupt_tail() -> io::Result<()> {
        let path = temp_path("corrupt-scan");
        let mut journal = DurableJournal::open(&path, limit())?;
        journal.append(b"good")?;
        journal.commit()?;
        let valid_len = usize::try_from(journal.len_bytes()).expect("small journal");
        drop(journal);
        OpenOptions::new()
            .append(true)
            .open(&path)?
            .write_all(b"XXXXgarbage!!")?;
        let scan = read_journal(&path, limit())?;
        assert_eq!(scan.records, [b"good".to_vec()]);
        assert_eq!(scan.valid_bytes, valid_len);
        assert_eq!(
            scan.stop,
            RecoveryStop::Corrupt {
                at_offset: valid_len
            }
        );
        std::fs::remove_file(path)
    }

    fn limit() -> NonZeroU32 {
        NonZeroU32::new(64).expect("positive payload limit")
    }

    fn temp_path(test_name: &str) -> PathBuf {
        std::env::temp_dir().join(format!(
            "flatcode-durable-journal-{}-{:?}-{test_name}",
            std::process::id(),
            std::thread::current().id()
        ))
    }
}
