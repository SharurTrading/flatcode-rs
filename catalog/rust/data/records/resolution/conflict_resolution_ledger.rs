//! Track explicit resolution decisions across a fixed conflict ID set.
//!
//! ```rust
//! use app_components::conflict_resolution_ledger::ConflictLedger;
//!
//! let mut ledger = ConflictLedger::new(["title", "owner"]);
//! assert_eq!(ledger.unresolved_count(), 2);
//! let title = app_components::conflict_resolution_ledger::Resolution::KeepLocal;
//! assert_eq!(ledger.record("title", title), Ok(None));
//! let owner = "ops";
//! let resolution = app_components::conflict_resolution_ledger::Resolution::Custom(owner);
//! assert_eq!(ledger.record("owner", resolution), Ok(None));
//! assert!(matches!(ledger.finalize(), Ok(decisions) if decisions.len() == 2));
//! ```

use std::{
    collections::{BTreeMap, BTreeSet},
    error::Error,
    fmt,
};

/// Caller-chosen outcome for one conflict entry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Resolution<V> {
    /// Accept the local candidate.
    KeepLocal,
    /// Accept the remote candidate.
    KeepRemote,
    /// Supply an explicit merged or replacement value.
    Custom(V),
}

/// Error returned when recording against an ID outside the fixed conflict set.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnknownConflictError<K, V> {
    /// Unrecognized or stale conflict identifier.
    pub id: K,
    /// Caller's unapplied resolution returned intact.
    pub rejected: Resolution<V>,
}

impl<K: fmt::Display, V> fmt::Display for UnknownConflictError<K, V> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "unknown conflict id: {}", self.id)
    }
}

impl<K: fmt::Display + fmt::Debug, V: fmt::Debug> Error for UnknownConflictError<K, V> {}

/// Error returned when clearing a decision for an ID outside the fixed conflict set.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UnknownConflictIdError;

impl fmt::Display for UnknownConflictIdError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "unknown conflict id")
    }
}

impl Error for UnknownConflictIdError {}

/// Error returned when attempting to finalize before every conflict is resolved.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct IncompleteLedgerError<K, V> {
    /// Original ledger returned intact so callers can record remaining items.
    pub ledger: ConflictLedger<K, V>,
    /// Conflict IDs that still have no recorded decision.
    pub missing: BTreeSet<K>,
}

impl<K, V> fmt::Display for IncompleteLedgerError<K, V> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "cannot finalize ledger with {} unresolved conflict(s)",
            self.missing.len()
        )
    }
}

impl<K: fmt::Debug, V: fmt::Debug> Error for IncompleteLedgerError<K, V> {}

/// Records explicit decisions for a fixed, immutable set of conflict IDs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ConflictLedger<K, V> {
    conflict_ids: BTreeSet<K>,
    decisions: BTreeMap<K, Resolution<V>>,
}

impl<K: Ord, V> ConflictLedger<K, V> {
    /// Creates a ledger governing the deduplicated set of `conflict_ids`.
    #[must_use]
    pub fn new(conflict_ids: impl IntoIterator<Item = K>) -> Self {
        Self {
            conflict_ids: conflict_ids.into_iter().collect(),
            decisions: BTreeMap::new(),
        }
    }

    /// Records or replaces the decision for `id`.
    ///
    /// Returns any prior decision for `id` on success.
    ///
    /// # Errors
    /// Returns [`UnknownConflictError`] with `resolution` intact without
    /// mutating the ledger if `id` is not in the fixed conflict set.
    pub fn record(
        &mut self,
        id: K,
        resolution: Resolution<V>,
    ) -> Result<Option<Resolution<V>>, UnknownConflictError<K, V>> {
        if !self.conflict_ids.contains(&id) {
            return Err(UnknownConflictError {
                id,
                rejected: resolution,
            });
        }
        Ok(self.decisions.insert(id, resolution))
    }

    /// Removes any recorded decision for `id` if it belongs to the ledger.
    ///
    /// # Errors
    /// Returns [`UnknownConflictIdError`] if `id` is not in the fixed conflict set.
    pub fn clear_decision(
        &mut self,
        id: &K,
    ) -> Result<Option<Resolution<V>>, UnknownConflictIdError> {
        if !self.conflict_ids.contains(id) {
            return Err(UnknownConflictIdError);
        }
        Ok(self.decisions.remove(id))
    }

    /// Returns the currently recorded decision for `id`, if any.
    #[must_use]
    pub fn decision(&self, id: &K) -> Option<&Resolution<V>> {
        self.decisions.get(id)
    }

    /// Total number of conflicts governed by this ledger.
    #[must_use]
    pub fn total_count(&self) -> usize {
        self.conflict_ids.len()
    }

    /// Number of conflicts still lacking a recorded decision.
    #[must_use]
    pub fn unresolved_count(&self) -> usize {
        self.conflict_ids.len().saturating_sub(self.decisions.len())
    }

    /// Returns references to all unresolved conflict IDs in ascending order.
    #[must_use]
    pub fn unresolved(&self) -> Vec<&K> {
        self.conflict_ids
            .iter()
            .filter(|id| !self.decisions.contains_key(*id))
            .collect()
    }

    /// Consumes the ledger and returns all decisions if every conflict has one.
    ///
    /// # Errors
    /// Returns [`IncompleteLedgerError`] with the ledger intact and the exact
    /// set of missing conflict IDs if any conflict remains unresolved.
    pub fn finalize(self) -> Result<BTreeMap<K, Resolution<V>>, IncompleteLedgerError<K, V>>
    where
        K: Clone,
    {
        if self.unresolved_count() > 0 {
            let missing = self
                .conflict_ids
                .iter()
                .filter(|id| !self.decisions.contains_key(*id))
                .cloned()
                .collect();
            return Err(IncompleteLedgerError {
                ledger: self,
                missing,
            });
        }
        Ok(self.decisions)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_unknown_conflict_ids_without_mutating_state() {
        let mut ledger = ConflictLedger::new(["a", "b"]);
        assert_eq!(ledger.record("a", Resolution::KeepLocal), Ok(None));
        let err = ledger
            .record("stale", Resolution::Custom(String::from("payload")))
            .unwrap_err();
        assert_eq!(err.id, "stale");
        assert_eq!(err.rejected, Resolution::Custom(String::from("payload")));
        assert_eq!(err.to_string(), "unknown conflict id: stale");
        assert_eq!(ledger.unresolved_count(), 1);
        assert_eq!(ledger.unresolved(), vec![&"b"]);
        assert_eq!(ledger.clear_decision(&"stale"), Err(UnknownConflictIdError));
    }

    #[test]
    fn allows_revising_and_clearing_known_decisions_before_finalize() {
        let mut ledger = ConflictLedger::new(["a", "b", "a"]);
        assert_eq!(ledger.total_count(), 2);
        assert_eq!(ledger.record("a", Resolution::KeepLocal), Ok(None));
        assert_eq!(
            ledger.record("a", Resolution::KeepRemote),
            Ok(Some(Resolution::KeepLocal))
        );
        assert_eq!(ledger.decision(&"a"), Some(&Resolution::KeepRemote));
        assert_eq!(
            ledger.clear_decision(&"a"),
            Ok(Some(Resolution::KeepRemote))
        );
        assert_eq!(ledger.unresolved_count(), 2);
        let incomplete = ledger.finalize().unwrap_err();
        assert_eq!(incomplete.missing, BTreeSet::from(["a", "b"]));
        assert_eq!(
            incomplete.to_string(),
            "cannot finalize ledger with 2 unresolved conflict(s)"
        );
        let mut resumed = incomplete.ledger;
        assert_eq!(resumed.record("a", Resolution::Custom(7)), Ok(None));
        assert_eq!(resumed.record("b", Resolution::KeepLocal), Ok(None));
        assert_eq!(
            resumed.finalize(),
            Ok(BTreeMap::from([
                ("a", Resolution::Custom(7)),
                ("b", Resolution::KeepLocal),
            ]))
        );
    }

    #[test]
    fn finalizes_empty_conflict_set_immediately() {
        let ledger = ConflictLedger::<&str, i32>::new([]);
        assert_eq!(ledger.total_count(), 0);
        assert_eq!(ledger.unresolved_count(), 0);
        assert_eq!(ledger.unresolved(), [] as [&&str; 0]);
        assert_eq!(ledger.finalize(), Ok(BTreeMap::new()));
    }
}
