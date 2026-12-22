//! Revision-guarded patch application returning rejected values intact on conflict.
//!
//! ```rust
//! use app_components::optimistic_patch::apply_optimistic_patch;
//!
//! let mut store = std::collections::BTreeMap::from([(1_u64, (2_u64, "v2"))]);
//! assert_eq!(
//!     apply_optimistic_patch(&mut store, &1, 1, "stale"),
//!     Err(
//!         app_components::optimistic_patch::PatchError::StaleRevision {
//!             expected: 1,
//!             actual: 2,
//!             rejected: "stale",
//!         }
//!     )
//! );
//! assert_eq!(
//!     apply_optimistic_patch(&mut store, &1, 2, "v3"),
//!     Ok((3, "v2"))
//! );
//! ```

use std::{collections::BTreeMap, error::Error, fmt};

/// Failure returned when a guarded patch cannot be applied.
///
/// The caller's `rejected` payload is always returned intact for retry or merge.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PatchError<V> {
    /// No record exists for the requested key.
    MissingRecord {
        /// Unapplied caller value returned intact.
        rejected: V,
    },
    /// Stored revision does not match the caller's expected revision.
    StaleRevision {
        /// Revision the caller expected.
        expected: u64,
        /// Revision currently stored.
        actual: u64,
        /// Unapplied caller value returned intact.
        rejected: V,
    },
    /// Incrementing the current revision would overflow `u64::MAX`.
    RevisionOverflow {
        /// Unapplied caller value returned intact.
        rejected: V,
    },
}

impl<V> fmt::Display for PatchError<V> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingRecord { .. } => write!(f, "target record does not exist"),
            Self::StaleRevision {
                expected, actual, ..
            } => write!(f, "expected revision {expected}, found {actual}"),
            Self::RevisionOverflow { .. } => write!(f, "revision counter overflow"),
        }
    }
}

impl<V: fmt::Debug> Error for PatchError<V> {}

/// Replaces `(revision, value)` under `key` only when the stored revision
/// equals `expected_revision` and incrementing it does not overflow `u64`.
/// Returns `(new_revision, previous_value)` on success.
///
/// # Errors
/// Returns [`PatchError`] carrying the rejected `next_value` intact without
/// modifying `store`.
pub fn apply_optimistic_patch<K: Ord, V>(
    store: &mut BTreeMap<K, (u64, V)>,
    key: &K,
    expected_revision: u64,
    next_value: V,
) -> Result<(u64, V), PatchError<V>> {
    let Some(entry) = store.get_mut(key) else {
        return Err(PatchError::MissingRecord {
            rejected: next_value,
        });
    };
    if entry.0 != expected_revision {
        return Err(PatchError::StaleRevision {
            expected: expected_revision,
            actual: entry.0,
            rejected: next_value,
        });
    }
    let Some(next_revision) = entry.0.checked_add(1) else {
        return Err(PatchError::RevisionOverflow {
            rejected: next_value,
        });
    };
    entry.0 = next_revision;
    let previous = std::mem::replace(&mut entry.1, next_value);
    Ok((next_revision, previous))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn returns_rejected_value_intact_on_missing_stale_or_overflowing_revision() {
        let mut store = BTreeMap::from([
            (1_u64, (5_u64, String::from("cur"))),
            (2, (u64::MAX, String::from("max"))),
        ]);
        assert_eq!(
            apply_optimistic_patch(&mut store, &99, 0, String::from("new")),
            Err(PatchError::MissingRecord {
                rejected: String::from("new")
            })
        );
        assert_eq!(
            apply_optimistic_patch(&mut store, &1, 4, String::from("stale")),
            Err(PatchError::StaleRevision {
                expected: 4,
                actual: 5,
                rejected: String::from("stale")
            })
        );
        assert_eq!(
            apply_optimistic_patch(&mut store, &2, u64::MAX, String::from("over")),
            Err(PatchError::RevisionOverflow {
                rejected: String::from("over")
            })
        );
        assert_eq!(store[&1], (5, String::from("cur")));
        assert_eq!(store[&2], (u64::MAX, String::from("max")));
    }

    #[test]
    fn advances_revision_and_returns_previous_value_on_matching_revision() {
        let mut store = BTreeMap::from([(1_u64, (0_u64, "initial"))]);
        assert_eq!(
            apply_optimistic_patch(&mut store, &1, 0, "updated"),
            Ok((1, "initial"))
        );
        assert_eq!(store[&1], (1, "updated"));
    }
}
