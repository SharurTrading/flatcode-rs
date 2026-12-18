//! Strictly monotonic replacement of versioned in-memory snapshots.

use std::fmt;

/// Rejection of a snapshot whose revision is not newer than the current one.
pub struct RevisionRejected<T> {
    attempted_revision: u64,
    current_revision: u64,
    snapshot: T,
}

impl<T> RevisionRejected<T> {
    /// Returns the revision that was rejected.
    #[must_use]
    pub fn attempted_revision(&self) -> u64 {
        self.attempted_revision
    }

    /// Returns the revision held by the gate at rejection time.
    #[must_use]
    pub fn current_revision(&self) -> u64 {
        self.current_revision
    }

    /// Recovers the rejected snapshot for caller-controlled handling.
    pub fn into_snapshot(self) -> T {
        self.snapshot
    }
}

impl<T> fmt::Debug for RevisionRejected<T> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("RevisionRejected")
            .field("attempted_revision", &self.attempted_revision)
            .field("current_revision", &self.current_revision)
            .finish_non_exhaustive()
    }
}

impl<T> fmt::Display for RevisionRejected<T> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "revision {} is not newer than current revision {}",
            self.attempted_revision, self.current_revision
        )
    }
}

impl<T> std::error::Error for RevisionRejected<T> {}

/// Stores one snapshot, replacing it only when its revision strictly increases.
///
/// Revisions use a single caller-defined ordering and never wrap. Gaps between
/// successive revisions are permitted. The gate performs no external writes.
pub struct RevisionGate<T> {
    revision: u64,
    snapshot: T,
}

impl<T> RevisionGate<T> {
    /// Creates a gate with an initial versioned snapshot.
    #[must_use]
    pub fn new(revision: u64, snapshot: T) -> Self {
        Self { revision, snapshot }
    }

    /// Replaces the stored snapshot when the supplied revision is greater.
    ///
    /// # Errors
    ///
    /// Returns the rejected snapshot together with the attempted and current
    /// revisions when the revision is equal or lower, leaving the gate unchanged.
    pub fn apply(&mut self, revision: u64, snapshot: T) -> Result<(), RevisionRejected<T>> {
        if revision <= self.revision {
            return Err(RevisionRejected {
                attempted_revision: revision,
                current_revision: self.revision,
                snapshot,
            });
        }
        *self = Self { revision, snapshot };
        Ok(())
    }

    /// Borrows the current versioned snapshot.
    #[must_use]
    pub fn current(&self) -> (u64, &T) {
        (self.revision, &self.snapshot)
    }

    /// Consumes the gate and returns the current versioned snapshot.
    #[must_use]
    pub fn into_current(self) -> (u64, T) {
        (self.revision, self.snapshot)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_only_newer_revisions_and_returns_rejected_snapshots() {
        let mut gate = RevisionGate::new(0, String::from("initial"));
        assert_eq!(gate.current(), (0, &String::from("initial")));

        gate.apply(5, String::from("newer"))
            .expect("newer revision is accepted");
        let equal = gate
            .apply(5, String::from("duplicate"))
            .expect_err("equal revision is rejected");
        assert_eq!(equal.attempted_revision(), 5);
        assert_eq!(equal.current_revision(), 5);
        assert_eq!(equal.into_snapshot(), "duplicate");
        let stale = gate
            .apply(1, String::from("older"))
            .expect_err("older revision is rejected");
        assert_eq!(stale.attempted_revision(), 1);
        assert_eq!(stale.current_revision(), 5);
        assert_eq!(stale.into_snapshot(), "older");
        assert_eq!(gate.current(), (5, &String::from("newer")));

        gate.apply(u64::MAX, String::from("last"))
            .expect("maximum revision is accepted");
        assert!(gate.apply(0, String::from("wrapped")).is_err());
        assert_eq!(gate.into_current(), (u64::MAX, String::from("last")));
    }
}
