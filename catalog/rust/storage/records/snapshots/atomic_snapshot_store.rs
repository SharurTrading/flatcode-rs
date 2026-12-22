//! A directory of named byte snapshots, each published in one atomic rename.

use crate::publish_bytes::publish_bytes;
use std::io;
use std::path::{Path, PathBuf};

/// Suffix of the staging file each save writes before renaming it into place.
const STAGING_SUFFIX: &str = ".part";

/// Named snapshots stored as plain files in one directory.
///
/// Every save writes and synchronizes a staging sibling (`<name>.part`) and
/// then renames it over the destination, so a reader sees either the whole
/// old snapshot or the whole new one, never a half-written file. A save that
/// fails after staging preserves any existing staging file and destination
/// for explicit reconciliation; in particular a leftover staging file makes
/// the next save of that name fail with `AlreadyExists` until it is removed.
/// Directory synchronization after the rename, and with it power-loss
/// guarantees, belongs to the caller. This store holds raw bytes; typed
/// record snapshots belong to the snapshot codec and file components.
///
/// Names must be plain file names: non-empty, without path separators, and
/// not ending in the reserved staging suffix `.part`.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AtomicSnapshotStore {
    dir: PathBuf,
}

impl AtomicSnapshotStore {
    /// Creates a store rooted at `dir`, which must already exist for saves.
    #[must_use]
    pub fn new(dir: impl Into<PathBuf>) -> Self {
        Self { dir: dir.into() }
    }

    /// Returns the directory holding the snapshots.
    #[must_use]
    pub fn dir(&self) -> &Path {
        &self.dir
    }

    /// Atomically replaces the snapshot `name` with `bytes`.
    ///
    /// # Errors
    ///
    /// Reports an invalid name as `InvalidInput`, an occupied staging file
    /// as `AlreadyExists`, and propagates write, sync and rename failures
    /// without truncating the existing snapshot.
    pub fn save(&self, name: &str, bytes: &[u8]) -> io::Result<()> {
        let path = self.validated_path(name)?;
        publish_bytes(&path, &self.staging_path(name), bytes)
    }

    /// Loads the snapshot `name`, or returns `None` when it does not exist.
    ///
    /// # Errors
    ///
    /// Reports an invalid name as `InvalidInput` and propagates read
    /// failures other than a missing file.
    pub fn load(&self, name: &str) -> io::Result<Option<Vec<u8>>> {
        let path = self.validated_path(name)?;
        match std::fs::read(path) {
            Ok(bytes) => Ok(Some(bytes)),
            Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(error) => Err(error),
        }
    }

    /// Lists stored snapshot names in sorted order, skipping staging files,
    /// subdirectories and names that are not valid text.
    ///
    /// # Errors
    ///
    /// Propagates directory read failures, including a missing directory.
    pub fn list(&self) -> io::Result<Vec<String>> {
        let mut names = Vec::new();
        for entry in std::fs::read_dir(&self.dir)? {
            let entry = entry?;
            if !entry.file_type()?.is_file() {
                continue;
            }
            let Some(name) = entry.file_name().into_string().ok() else {
                continue;
            };
            if name.ends_with(STAGING_SUFFIX) {
                continue;
            }
            names.push(name);
        }
        names.sort_unstable();
        Ok(names)
    }

    /// Joins a validated plain file name onto the store directory.
    fn validated_path(&self, name: &str) -> io::Result<PathBuf> {
        if !is_plain_name(name) {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "snapshot name must be a plain file name",
            ));
        }
        Ok(self.dir.join(name))
    }

    /// Builds the staging sibling path for an already-validated name.
    fn staging_path(&self, name: &str) -> PathBuf {
        self.dir.join(format!("{name}{STAGING_SUFFIX}"))
    }
}

/// Returns whether `name` is a plain, non-staging file name.
fn is_plain_name(name: &str) -> bool {
    !name.is_empty()
        && name != "."
        && name != ".."
        && !name.contains('/')
        && !name.contains('\\')
        && !name.ends_with(STAGING_SUFFIX)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn save_then_load_round_trips_and_replaces_bytes() -> io::Result<()> {
        let directory = temp_dir("round-trip");
        std::fs::create_dir(&directory)?;
        let store = AtomicSnapshotStore::new(directory.clone());
        assert_eq!(store.dir(), directory.as_path());
        assert_eq!(store.load("state")?, None);
        store.save("state", b"first")?;
        assert_eq!(store.load("state")?, Some(b"first".to_vec()));
        store.save("state", b"second")?;
        assert_eq!(store.load("state")?, Some(b"second".to_vec()));
        assert!(!directory.join("state.part").try_exists()?);
        std::fs::remove_dir_all(directory)
    }

    #[test]
    fn list_returns_sorted_names_without_staging_files_or_directories() -> io::Result<()> {
        let directory = temp_dir("listing");
        std::fs::create_dir(&directory)?;
        let store = AtomicSnapshotStore::new(directory.clone());
        assert_eq!(store.list()?, Vec::<String>::new());
        store.save("beta", b"2")?;
        store.save("alpha", b"1")?;
        std::fs::write(directory.join("alpha.part"), b"stale")?;
        std::fs::create_dir(directory.join("nested"))?;
        assert_eq!(store.list()?, ["alpha", "beta"]);
        std::fs::remove_dir_all(directory)
    }

    #[test]
    fn invalid_names_are_rejected_by_save_and_load() -> io::Result<()> {
        let directory = temp_dir("invalid-names");
        std::fs::create_dir(&directory)?;
        let store = AtomicSnapshotStore::new(directory.clone());
        for name in ["", ".", "..", "a/b", "a\\b", "x.part", "/abs"] {
            assert_eq!(
                store.save(name, b"nope").unwrap_err().kind(),
                io::ErrorKind::InvalidInput,
                "save {name:?}"
            );
            assert_eq!(
                store.load(name).unwrap_err().kind(),
                io::ErrorKind::InvalidInput,
                "load {name:?}"
            );
        }
        assert_eq!(store.list()?, Vec::<String>::new());
        std::fs::remove_dir_all(directory)
    }

    #[test]
    fn missing_snapshot_loads_as_none_but_missing_directory_errors() -> io::Result<()> {
        let directory = temp_dir("missing");
        std::fs::create_dir(&directory)?;
        let store = AtomicSnapshotStore::new(directory.clone());
        assert_eq!(store.load("absent")?, None);
        std::fs::remove_dir(&directory)?;
        let gone = AtomicSnapshotStore::new(directory);
        assert_eq!(gone.list().unwrap_err().kind(), io::ErrorKind::NotFound);
        assert!(gone.save("state", b"x").is_err());
        Ok(())
    }

    #[test]
    fn occupied_staging_file_preserves_the_existing_snapshot() -> io::Result<()> {
        let directory = temp_dir("staging-clash");
        std::fs::create_dir(&directory)?;
        let store = AtomicSnapshotStore::new(directory.clone());
        store.save("state", b"published")?;
        std::fs::write(directory.join("state.part"), b"leftover")?;
        let error = store.save("state", b"replacement").unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::AlreadyExists);
        assert_eq!(store.load("state")?, Some(b"published".to_vec()));
        std::fs::remove_file(directory.join("state.part"))?;
        store.save("state", b"replacement")?;
        assert_eq!(store.load("state")?, Some(b"replacement".to_vec()));
        std::fs::remove_dir_all(directory)
    }

    #[test]
    fn empty_and_binary_snapshots_round_trip_exactly() -> io::Result<()> {
        let directory = temp_dir("binary");
        std::fs::create_dir(&directory)?;
        let store = AtomicSnapshotStore::new(directory.clone());
        store.save("empty", b"")?;
        assert_eq!(store.load("empty")?, Some(Vec::new()));
        let bytes: Vec<u8> = (0_u32..300)
            .map(|value| {
                u8::try_from(value.checked_rem(251).expect("nonzero divisor")).expect("fits u8")
            })
            .collect();
        store.save("blob.bin", &bytes)?;
        assert_eq!(store.load("blob.bin")?, Some(bytes));
        assert_eq!(store.list()?, ["blob.bin", "empty"]);
        std::fs::remove_dir_all(directory)
    }

    fn temp_dir(test_name: &str) -> PathBuf {
        std::env::temp_dir().join(format!(
            "flatcode-snapshot-store-{}-{:?}-{test_name}",
            std::process::id(),
            std::thread::current().id()
        ))
    }
}
