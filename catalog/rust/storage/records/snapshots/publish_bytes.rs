//! Publish an already encoded file in a single rename.

use std::fs::OpenOptions;
use std::io::{self, Write};
use std::path::Path;

/// Writes and syncs a new staging file before replacing the destination.
///
/// Use distinct sibling paths in a trusted directory with one writer and
/// atomic rename support. Directory sync and recovery after power loss
/// belong to the caller. A failed operation may leave the staging file.
///
/// # Errors
/// Rejects invalid paths and occupied staging names. Propagates write,
/// sync and rename errors without truncating the destination.
pub fn publish_bytes(path: &Path, staging: &Path, bytes: &[u8]) -> io::Result<()> {
    if path == staging
        || path.parent() != staging.parent()
        || path.file_name().is_none()
        || staging.file_name().is_none()
    {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "file staging must be a distinct sibling",
        ));
    }
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(staging)?;
    file.write_all(bytes)?;
    file.sync_all()?;
    drop(file);
    std::fs::rename(staging, path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_the_destination_itself_and_paths_in_another_directory() {
        let path = Path::new("proofs/ledger");
        for staging in [path, Path::new("archive/ledger")] {
            let error = publish_bytes(path, staging, b"draft").unwrap_err();
            assert_eq!(error.kind(), io::ErrorKind::InvalidInput);
        }
    }

    #[test]
    fn occupied_staging_preserves_both_files_before_a_successful_retry() -> io::Result<()> {
        let directory = std::env::temp_dir().join(format!(
            "flatcode-publish-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        std::fs::create_dir(&directory)?;
        let ledger = directory.join("ledger");
        let staging = directory.join("next");
        publish_bytes(&ledger, &staging, b"first edition")?;
        std::fs::write(&staging, b"reserved")?;

        let error = publish_bytes(&ledger, &staging, b"second").unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::AlreadyExists);
        assert_eq!(std::fs::read(&ledger)?, b"first edition");
        assert_eq!(std::fs::read(&staging)?, b"reserved");

        std::fs::remove_file(&staging)?;
        publish_bytes(&ledger, &staging, b"second")?;
        assert_eq!(std::fs::read(&ledger)?, b"second");
        assert!(!staging.try_exists()?);
        std::fs::remove_dir_all(directory)
    }
}
