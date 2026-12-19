//! Exclusive file access and strict replay of bounded append-only records.

use crate::read_record_frame::read_record_frame;
use crate::record_frame::record_frame;
use std::fs::{File, OpenOptions};
use std::io::{self, Write};
use std::num::NonZeroU32;
use std::path::Path;

/// A locked, append-only journal with fail-closed handling of uncertain writes.
///
/// All writers must cooperate with file locking. Do not replace or rename the
/// active file. File content sync success does not establish directory durability.
#[derive(Debug)]
pub struct JournalFile {
    file: File,
    max_payload: NonZeroU32,
    poisoned: bool,
}

impl JournalFile {
    /// Opens or creates a journal, acquires an exclusive lock, and replays each frame.
    ///
    /// # Errors
    ///
    /// Reports lock, I/O, corrupt-frame and replay errors. The replay callback
    /// sees each valid prefix frame before any subsequent error.
    pub fn open(
        path: &Path,
        max_payload: NonZeroU32,
        mut replay: impl FnMut(&[u8]) -> io::Result<()>,
    ) -> io::Result<Self> {
        let mut file = OpenOptions::new()
            .read(true)
            .append(true)
            .create(true)
            .open(path)?;
        file.try_lock().map_err(io::Error::from)?;
        while let Some(payload) = read_record_frame(&mut file, max_payload)? {
            replay(&payload)?;
        }
        Ok(Self {
            file,
            max_payload,
            poisoned: false,
        })
    }

    /// Appends a frame and requests file content synchronization.
    ///
    /// # Errors
    ///
    /// Rejects oversized input before writing. Any write or sync error poisons
    /// this handle because the on-disk outcome is uncertain. Reopen to reconcile.
    pub fn append(&mut self, payload: &[u8]) -> io::Result<()> {
        if self.poisoned {
            return Err(io::Error::other("journal write outcome is uncertain"));
        }
        let frame = record_frame(payload, self.max_payload)?;
        let result = self
            .file
            .write_all(&frame)
            .and_then(|()| self.file.sync_data());
        if result.is_err() {
            self.poisoned = true;
        }
        result
    }

    /// Reports whether an append had an uncertain outcome.
    #[must_use]
    pub const fn is_poisoned(&self) -> bool {
        self.poisoned
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exclusive_open_replays_records_rejects_corruption_and_poisons_failed_writer()
    -> io::Result<()> {
        let path = std::env::temp_dir().join(format!(
            "flatcode-journal-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        let file = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)?;
        drop(file);
        let limit = NonZeroU32::new(3).expect("positive payload limit");
        let mut journal = JournalFile::open(&path, limit, |_| Ok(()))?;
        assert!(JournalFile::open(&path, limit, |_| Ok(())).is_err());
        assert!(journal.append(b"long").is_err());
        assert!(!journal.is_poisoned());
        journal.append(b"abc")?;
        journal.append(b"")?;
        drop(journal);
        let mut replayed = Vec::new();
        drop(JournalFile::open(&path, limit, |data| {
            replayed.push(data.to_vec());
            Ok(())
        })?);
        assert_eq!(replayed, [b"abc".to_vec(), vec![]]);
        let mut broken = JournalFile {
            file: File::open(&path)?,
            max_payload: limit,
            poisoned: false,
        };
        assert!(broken.append(b"abc").is_err());
        assert!(broken.is_poisoned());
        assert!(broken.append(b"").is_err());
        drop(broken);
        OpenOptions::new()
            .append(true)
            .open(&path)?
            .write_all(b"F")?;
        assert!(JournalFile::open(&path, limit, |_| Ok(())).is_err());
        std::fs::remove_file(path)?;
        Ok(())
    }
}
