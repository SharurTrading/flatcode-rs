//! Publication and strict loading of framed record snapshots.

use crate::read_record_frame::read_record_frame;
use crate::record_frame::record_frame;
use crate::snapshot_codec::{RecordSnapshot, decode_snapshot, encode_snapshot};
use std::fs::{File, OpenOptions};
use std::io::{self, Write};
use std::num::NonZeroU32;
use std::path::Path;

/// Publishes a complete framed snapshot through a caller-selected staging path.
///
/// Both paths must be distinct children of the same directory. Requires a
/// trusted directory, exclusive writer and a filesystem supporting atomic rename
/// replacement. Synchronizes staging file content before rename. Directory
/// synchronization and power-loss guarantees are outside this operation.
/// A failed write may leave a staging file for explicit reconciliation.
///
/// # Errors
///
/// Reports path constraints, encoding failures, staging collisions, write,
/// synchronization and rename errors; an existing staging file is preserved.
pub fn publish_snapshot(
    path: &Path,
    staging: &Path,
    snapshot: &RecordSnapshot,
    max_payload: NonZeroU32,
) -> io::Result<()> {
    if path == staging
        || path.parent() != staging.parent()
        || path.file_name().is_none()
        || staging.file_name().is_none()
    {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "snapshot staging must be a distinct sibling",
        ));
    }
    let payload = encode_snapshot(snapshot, max_payload)?;
    let frame = record_frame(&payload, max_payload)?;
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(staging)?;
    file.write_all(&frame)?;
    file.sync_all()?;
    drop(file);
    std::fs::rename(staging, path)
}

/// Loads one complete, checksummed snapshot, rejecting extra data.
///
/// # Errors
///
/// Reports missing files, frame failures, invalid snapshot content or trailing data.
pub fn load_snapshot(path: &Path, max_payload: NonZeroU32) -> io::Result<RecordSnapshot> {
    let mut file = File::open(path)?;
    let payload = read_record_frame(&mut file, max_payload)?
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "missing snapshot frame"))?;
    if read_record_frame(&mut file, max_payload)?.is_some() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "extra snapshot frame",
        ));
    }
    decode_snapshot(&payload)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    #[test]
    fn failed_publication_preserves_snapshot_and_successful_publication_replaces_it()
    -> io::Result<()> {
        let directory =
            std::env::temp_dir().join(format!("flatcode-snapshot-{}", std::process::id()));
        std::fs::create_dir(&directory)?;
        let path = directory.join("snapshot");
        let staging = directory.join("staging");
        let limit = NonZeroU32::new(64).expect("positive payload limit");
        let initial = RecordSnapshot {
            revision: 0,
            records: BTreeMap::new(),
        };
        publish_snapshot(&path, &staging, &initial, limit)?;
        assert_eq!(load_snapshot(&path, limit)?, initial);
        let next = RecordSnapshot {
            revision: 1,
            records: BTreeMap::from([(vec![1], vec![2])]),
        };
        std::fs::write(&staging, b"reserved")?;
        assert!(publish_snapshot(&path, &staging, &next, limit).is_err());
        assert_eq!(std::fs::read(&staging)?, b"reserved");
        assert_eq!(load_snapshot(&path, limit)?, initial);
        std::fs::remove_file(&staging)?;
        assert!(publish_snapshot(&path, &path, &next, limit).is_err());
        publish_snapshot(&path, &staging, &next, limit)?;
        assert_eq!(load_snapshot(&path, limit)?, next);
        OpenOptions::new()
            .append(true)
            .open(&path)?
            .write_all(b"F")?;
        assert!(load_snapshot(&path, limit).is_err());
        std::fs::remove_dir_all(directory)?;
        Ok(())
    }
}
