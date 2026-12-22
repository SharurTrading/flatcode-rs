//! A snapshotting projection whose snapshots survive in a file store.

pub use crate::atomic_snapshot_store::AtomicSnapshotStore;
pub use crate::snapshotting_projection::{
    EventStore, SnapshotTrigger, SnapshottingProjection, SnapshottingRunReport,
};
use std::hash::Hash;
use std::io;
use std::path::PathBuf;

/// Bytes prefixing every saved snapshot: the position, little-endian.
const POSITION_BYTES: usize = 8;

/// A projection that persists each fresh snapshot to an atomic file store.
///
/// This wraps [`SnapshottingProjection`], which owns the state, position
/// and in-memory snapshot cadence, and adds durability: whenever a run
/// leaves a snapshot newer than the last one saved, the snapshot is
/// written through [`AtomicSnapshotStore`] under a fixed name. The saved
/// format is owned here — an 8-byte little-endian position prefix
/// followed by the caller's encoded state. `encode_state` and
/// `decode_state` only ever see the state bytes after the prefix, so a
/// caller cannot desynchronize the saved position from the saved state.
///
/// Opening loads the stored snapshot when one exists and resumes after
/// its position; with no snapshot file the projection starts fresh from
/// the caller's initial state. A stored snapshot that is too short or
/// that `decode_state` rejects fails the open with `InvalidData`
/// instead of silently restarting from zero and replaying over state
/// the caller believed was saved.
pub struct DurableProjection<S: Clone> {
    inner: SnapshottingProjection<S>,
    store: AtomicSnapshotStore,
    name: String,
    encode_state: fn(&S) -> Vec<u8>,
    /// Position of the newest snapshot known to be in the store.
    last_saved: Option<u64>,
}

impl<S: Clone> DurableProjection<S> {
    /// Open the projection named `name` in the snapshot directory `dir`.
    ///
    /// When a snapshot exists it is decoded and the projection resumes
    /// after its saved position; otherwise it starts at `initial`.
    ///
    /// # Errors
    /// Propagates store read failures, reports an invalid snapshot name
    /// as `InvalidInput`, and reports a short or undecodable stored
    /// snapshot as `InvalidData`.
    pub fn open(
        dir: impl Into<PathBuf>,
        name: impl Into<String>,
        trigger: SnapshotTrigger,
        initial: S,
        encode_state: fn(&S) -> Vec<u8>,
        decode_state: fn(&[u8]) -> Option<S>,
    ) -> io::Result<Self> {
        let store = AtomicSnapshotStore::new(dir);
        let name = name.into();
        let (inner, last_saved) = match store.load(&name)? {
            Some(bytes) => {
                let prefix = bytes.get(..POSITION_BYTES).ok_or_else(|| {
                    io::Error::new(io::ErrorKind::InvalidData, "snapshot decode failed")
                })?;
                let position_bytes: [u8; POSITION_BYTES] = prefix.try_into().map_err(|_| {
                    io::Error::new(io::ErrorKind::InvalidData, "snapshot decode failed")
                })?;
                let position = u64::from_le_bytes(position_bytes);
                let state_bytes = bytes.get(POSITION_BYTES..).ok_or_else(|| {
                    io::Error::new(io::ErrorKind::InvalidData, "snapshot decode failed")
                })?;
                let state = decode_state(state_bytes).ok_or_else(|| {
                    io::Error::new(io::ErrorKind::InvalidData, "snapshot decode failed")
                })?;
                (
                    SnapshottingProjection::from_snapshot(state, position, trigger),
                    Some(position),
                )
            }
            None => (SnapshottingProjection::new(initial, trigger), None),
        };
        Ok(Self {
            inner,
            store,
            name,
            encode_state,
            last_saved,
        })
    }

    /// Apply up to `max_events` unapplied events, persisting a fresh
    /// snapshot when the run produced one newer than the last saved.
    ///
    /// # Errors
    /// Propagates snapshot save failures. The events stay applied in
    /// memory when saving fails; the stored snapshot is then older
    /// than the in-memory position, and reopening resumes from the
    /// stored snapshot and reapplies the difference.
    pub fn run<Id, E>(
        &mut self,
        store: &EventStore<Id, E>,
        max_events: usize,
        now_tick: u64,
        evolve: &mut impl FnMut(&mut S, &E),
    ) -> io::Result<SnapshottingRunReport>
    where
        Id: Eq + Hash + Clone,
    {
        let report = self.inner.run(store, max_events, now_tick, evolve);
        if let Some((position, state)) = self.inner.latest_snapshot() {
            let needs_save = self.last_saved.is_none_or(|saved| position > saved);
            if needs_save {
                let mut bytes = position.to_le_bytes().to_vec();
                bytes.extend_from_slice(&(self.encode_state)(state));
                self.store.save(&self.name, &bytes)?;
                self.last_saved = Some(position);
            }
        }
        Ok(report)
    }

    /// Return the current projection state.
    #[must_use]
    pub fn state(&self) -> &S {
        self.inner.state()
    }

    /// Return the last applied global position; zero means none yet.
    #[must_use]
    pub fn position(&self) -> u64 {
        self.inner.position()
    }

    /// Return the snapshot name this projection persists under.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Return the position of the newest snapshot in the store, if any.
    #[must_use]
    pub const fn last_saved_position(&self) -> Option<u64> {
        self.last_saved
    }

    /// Borrow the wrapped in-memory projection.
    #[must_use]
    pub const fn inner(&self) -> &SnapshottingProjection<S> {
        &self.inner
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::snapshotting_projection::ExpectedVersion;

    const ENCODE: fn(&i64) -> Vec<u8> = |state| state.to_le_bytes().to_vec();

    fn decode(bytes: &[u8]) -> Option<i64> {
        let array: [u8; 8] = bytes.try_into().ok()?;
        Some(i64::from_le_bytes(array))
    }

    fn trigger(every_events: u64) -> SnapshotTrigger {
        SnapshotTrigger::new(every_events, 0, 0).expect("valid trigger")
    }

    fn store_with(events: &[i64]) -> EventStore<&'static str, i64> {
        let mut store = EventStore::new();
        if !events.is_empty() {
            store
                .append("s", ExpectedVersion::Any, events.to_vec())
                .expect("append events");
        }
        store
    }

    fn sum(
        projection: &mut DurableProjection<i64>,
        store: &EventStore<&'static str, i64>,
        max: usize,
    ) -> io::Result<SnapshottingRunReport> {
        projection.run(store, max, 0, &mut |state, event| {
            *state = state.saturating_add(*event);
        })
    }

    #[test]
    fn fresh_open_starts_from_initial_state() -> io::Result<()> {
        let directory = temp_dir("fresh");
        std::fs::create_dir(&directory)?;
        let projection =
            DurableProjection::open(&directory, "proj", trigger(2), 40_i64, ENCODE, decode)?;
        assert_eq!(projection.state(), &40);
        assert_eq!(projection.position(), 0);
        assert_eq!(projection.last_saved_position(), None);
        assert_eq!(projection.name(), "proj");
        std::fs::remove_dir_all(directory)
    }

    #[test]
    fn snapshot_persists_and_reopen_restores_state_and_position() -> io::Result<()> {
        let directory = temp_dir("persist");
        std::fs::create_dir(&directory)?;
        let store = store_with(&[1, 2, 3, 4]);
        let mut projection =
            DurableProjection::open(&directory, "proj", trigger(2), 0_i64, ENCODE, decode)?;
        let report = sum(&mut projection, &store, 2)?;
        assert!(report.snapshot_taken);
        assert_eq!(projection.last_saved_position(), Some(2));
        drop(projection);
        let mut reopened =
            DurableProjection::open(&directory, "proj", trigger(2), 999_i64, ENCODE, decode)?;
        assert_eq!(reopened.state(), &3);
        assert_eq!(reopened.position(), 2);
        assert_eq!(reopened.last_saved_position(), Some(2));
        let report = sum(&mut reopened, &store, 10)?;
        assert_eq!(report.applied, 2);
        assert_eq!(reopened.state(), &10);
        assert_eq!(reopened.last_saved_position(), Some(4));
        std::fs::remove_dir_all(directory)
    }

    #[test]
    fn run_without_a_snapshot_saves_nothing() -> io::Result<()> {
        let directory = temp_dir("no-snapshot");
        std::fs::create_dir(&directory)?;
        let store = store_with(&[5]);
        let mut projection =
            DurableProjection::open(&directory, "proj", trigger(100), 0_i64, ENCODE, decode)?;
        let report = sum(&mut projection, &store, 10)?;
        assert_eq!(report.applied, 1);
        assert!(!report.snapshot_taken);
        assert_eq!(projection.last_saved_position(), None);
        assert!(!directory.join("proj").try_exists()?);
        std::fs::remove_dir_all(directory)
    }

    #[test]
    fn short_snapshot_bytes_fail_open_with_invalid_data() -> io::Result<()> {
        let directory = temp_dir("short");
        std::fs::create_dir(&directory)?;
        std::fs::write(directory.join("proj"), b"tiny")?;
        let error = DurableProjection::open(&directory, "proj", trigger(1), 0_i64, ENCODE, decode)
            .err()
            .expect("short snapshot rejected");
        assert_eq!(error.kind(), io::ErrorKind::InvalidData);
        std::fs::remove_dir_all(directory)
    }

    #[test]
    fn undecodable_snapshot_bytes_fail_open_with_invalid_data() -> io::Result<()> {
        let directory = temp_dir("undecodable");
        std::fs::create_dir(&directory)?;
        let mut bytes = 3_u64.to_le_bytes().to_vec();
        bytes.extend_from_slice(b"not-an-i64!");
        std::fs::write(directory.join("proj"), bytes)?;
        let error = DurableProjection::open(&directory, "proj", trigger(1), 0_i64, ENCODE, decode)
            .err()
            .expect("undecodable snapshot rejected");
        assert_eq!(error.kind(), io::ErrorKind::InvalidData);
        std::fs::remove_dir_all(directory)
    }

    #[test]
    fn saved_format_is_position_prefix_then_encoded_state() -> io::Result<()> {
        let directory = temp_dir("format");
        std::fs::create_dir(&directory)?;
        let store = store_with(&[10, 20]);
        let mut projection =
            DurableProjection::open(&directory, "proj", trigger(1), 0_i64, ENCODE, decode)?;
        sum(&mut projection, &store, 10)?;
        let raw = std::fs::read(directory.join("proj"))?;
        let mut expected = 2_u64.to_le_bytes().to_vec();
        expected.extend_from_slice(&30_i64.to_le_bytes());
        assert_eq!(raw, expected);
        std::fs::remove_dir_all(directory)
    }

    #[test]
    fn a_later_snapshot_overwrites_the_earlier_one() -> io::Result<()> {
        let directory = temp_dir("overwrite");
        std::fs::create_dir(&directory)?;
        let mut store = store_with(&[1]);
        let mut projection =
            DurableProjection::open(&directory, "proj", trigger(1), 0_i64, ENCODE, decode)?;
        sum(&mut projection, &store, 10)?;
        assert_eq!(projection.last_saved_position(), Some(1));
        store
            .append("s", ExpectedVersion::Any, vec![2])
            .expect("append later event");
        sum(&mut projection, &store, 10)?;
        assert_eq!(projection.last_saved_position(), Some(2));
        drop(projection);
        let reopened =
            DurableProjection::open(&directory, "proj", trigger(1), 0_i64, ENCODE, decode)?;
        assert_eq!(reopened.state(), &3);
        assert_eq!(reopened.position(), 2);
        assert_eq!(reopened.inner().latest_snapshot(), Some((2, &3)));
        std::fs::remove_dir_all(directory)
    }

    fn temp_dir(test_name: &str) -> PathBuf {
        std::env::temp_dir().join(format!(
            "flatcode-durable-projection-{}-{:?}-{test_name}",
            std::process::id(),
            std::thread::current().id()
        ))
    }
}
