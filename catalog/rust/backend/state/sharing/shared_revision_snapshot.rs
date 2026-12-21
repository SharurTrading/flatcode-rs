//! Share immutable snapshots across threads while committing replacements only for the expected current revision.

use std::sync::{Arc, RwLock};

/// A shared snapshot with the revision under which it was published.
#[derive(Debug)]
pub struct Snapshot<T> {
    revision: u64,
    value: Arc<T>,
}

impl<T> Clone for Snapshot<T> {
    fn clone(&self) -> Self {
        Self {
            revision: self.revision,
            value: Arc::clone(&self.value),
        }
    }
}

impl<T> Snapshot<T> {
    /// Return snapshot revision.
    #[must_use]
    pub const fn revision(&self) -> u64 {
        self.revision
    }

    /// Borrow the retained immutable value.
    #[must_use]
    pub fn value(&self) -> &T {
        &self.value
    }
}

/// Snapshot lock was poisoned.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SnapshotPoisoned;

/// Replacement rejection retaining the proposed owned value.
#[derive(Debug, PartialEq, Eq)]
pub enum SnapshotReplaceError<T> {
    /// Snapshot revision changed before replacement.
    Stale {
        /// Actual live revision.
        current: u64,
        /// Original replacement value.
        candidate: T,
    },
    /// Revision counter cannot advance.
    Exhausted(T),
    /// Snapshot lock was poisoned.
    Poisoned(T),
}

/// Synchronized immutable snapshot owner.
pub struct SharedRevisionSnapshot<T> {
    state: RwLock<Snapshot<T>>,
}

impl<T> SharedRevisionSnapshot<T> {
    /// Create a revision-zero snapshot owner.
    #[must_use]
    pub fn new(initial: T) -> Self {
        Self {
            state: RwLock::new(Snapshot {
                revision: 0,
                value: Arc::new(initial),
            }),
        }
    }

    /// Clone a shared handle to the current immutable snapshot.
    ///
    /// # Errors
    /// Returns an error if the underlying lock is poisoned.
    pub fn snapshot(&self) -> Result<Snapshot<T>, SnapshotPoisoned> {
        let state = self.state.read().map_err(|_| SnapshotPoisoned)?;
        Ok((*state).clone())
    }

    /// Replace the live snapshot only if its revision matches expected.
    ///
    /// # Errors
    /// Preserves candidate ownership on stale revision, revision exhaustion or poisoned lock.
    pub fn replace(
        &self,
        expected: u64,
        candidate: T,
    ) -> Result<Snapshot<T>, SnapshotReplaceError<T>> {
        let Ok(mut state) = self.state.write() else {
            return Err(SnapshotReplaceError::Poisoned(candidate));
        };
        if state.revision != expected {
            return Err(SnapshotReplaceError::Stale {
                current: state.revision,
                candidate,
            });
        }
        let Some(revision) = state.revision.checked_add(1) else {
            return Err(SnapshotReplaceError::Exhausted(candidate));
        };
        let next = Snapshot {
            revision,
            value: Arc::new(candidate),
        };
        let previous = std::mem::replace(&mut *state, next.clone());
        drop(state);
        // Dropping the previous allocation may execute application code in its destructor.
        drop(previous);
        Ok(next)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retained_reader_sees_prior_value_after_successful_replacement() {
        let owner = SharedRevisionSnapshot::new(String::from("old"));
        let previous = owner.snapshot().expect("available");
        let next = owner
            .replace(previous.revision(), String::from("new"))
            .expect("committed");
        assert_eq!(previous.value(), "old");
        assert_eq!(next.value(), "new");
        assert_eq!(next.revision(), 1);
        assert_eq!(owner.snapshot().expect("available").revision(), 1);
    }

    #[test]
    fn stale_writer_retains_candidate_and_live_state() {
        let owner = SharedRevisionSnapshot::new(String::from("initial"));
        owner.replace(0, String::from("first")).expect("committed");
        let error = owner.replace(0, String::from("loser")).expect_err("stale");
        assert_eq!(
            error,
            SnapshotReplaceError::Stale {
                current: 1,
                candidate: String::from("loser")
            }
        );
        assert_eq!(owner.snapshot().expect("available").value(), "first");
    }

    #[test]
    fn only_one_thread_commits_against_same_revision() {
        let owner = SharedRevisionSnapshot::new(0);
        let (left, right) = std::thread::scope(|scope| {
            let left = scope.spawn(|| owner.replace(0, 1));
            let right = scope.spawn(|| owner.replace(0, 2));
            (left.join().expect("worker"), right.join().expect("worker"))
        });
        assert_eq!(usize::from(left.is_ok()) + usize::from(right.is_ok()), 1);
        assert_eq!(owner.snapshot().expect("available").revision(), 1);
    }

    #[test]
    fn rejects_revision_exhaustion_without_replacement() {
        let owner = SharedRevisionSnapshot::new(7);
        owner.state.write().expect("available").revision = u64::MAX;
        assert_eq!(
            owner.replace(u64::MAX, 8).expect_err("exhausted"),
            SnapshotReplaceError::Exhausted(8)
        );
        assert_eq!(owner.snapshot().expect("available").value(), &7);
    }
}
