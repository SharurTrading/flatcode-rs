//! Staged atomic batch transaction over [`RecordIndex`].
//!
//! ```rust
//! use app_components::search_batch_transaction::SearchBatchTransaction;
//! use app_components::search_batch_transaction::{BatchCommitSummary, BatchError, RecordIndex};
//! use std::num::NonZeroUsize;
//!
//! let mut index = RecordIndex::default();
//! let mut tx = SearchBatchTransaction::new(&mut index);
//! tx.upsert(1, "alpha-record", "rust safety");
//! tx.upsert(2, "beta-record", "memory safety");
//! let summary = tx.commit().map_err(|_| "batch rejected")?;
//! assert_eq!(
//!     summary,
//!     BatchCommitSummary {
//!         upserted: 2,
//!         deleted: 0,
//!     }
//! );
//!
//! let mut conflict = SearchBatchTransaction::new(&mut index);
//! conflict.upsert(1, "new", "new");
//! conflict.delete(1);
//! let rejected = conflict.commit();
//! assert!(matches!(
//!     rejected,
//!     Err(err) if err.error == BatchError::DuplicateId { id: 1 } && err.ops.len() == 2
//! ));
//! assert_eq!(index.page("rust", 0, NonZeroUsize::MIN), (1, vec![1]));
//! Ok::<(), &str>(())
//! ```

pub use crate::record_index::RecordIndex;
use std::{collections::BTreeSet, error::Error, fmt};

/// One staged mutation queued for atomic commit to a [`RecordIndex`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BatchOp<T> {
    /// Inserts or replaces record `id` with `record` and indexed `text`.
    Upsert {
        /// Stable record identifier.
        id: u64,
        /// Record payload to store.
        record: T,
        /// Searchable text snapshot for `record`.
        text: String,
    },
    /// Removes record `id` and its indexed terms if present.
    Delete {
        /// Stable record identifier.
        id: u64,
    },
}

impl<T> BatchOp<T> {
    /// Returns the target record identifier for this staged operation.
    #[must_use]
    pub const fn id(&self) -> u64 {
        match self {
            Self::Upsert { id, .. } | Self::Delete { id } => *id,
        }
    }
}

/// Validation failure rejecting a staged batch without mutating the index.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BatchError {
    /// More than one staged operation targeted the same record ID.
    DuplicateId {
        /// Conflicting record identifier.
        id: u64,
    },
    /// A caller-supplied validation predicate rejected an operation.
    ValidationRejected {
        /// Zero-based index of the rejected operation in staging order.
        index: usize,
        /// Target record identifier.
        id: u64,
        /// Caller-provided rejection reason.
        reason: String,
    },
}

impl fmt::Display for BatchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DuplicateId { id } => write!(f, "duplicate staged operation for id {id}"),
            Self::ValidationRejected { index, id, reason } => {
                write!(f, "operation {index} for id {id} rejected: {reason}")
            }
        }
    }
}

impl Error for BatchError {}

/// Failure returned when a batch fails validation, returning all staged
/// operations so the caller retains ownership of unapplied records.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BatchCommitError<T> {
    /// Reason the batch was rejected.
    pub error: BatchError,
    /// Staged operations preserved intact without mutating the index.
    pub ops: Vec<BatchOp<T>>,
}

impl<T> fmt::Display for BatchCommitError<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.error.fmt(f)
    }
}

impl<T: fmt::Debug> Error for BatchCommitError<T> {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        Some(&self.error)
    }
}

/// Outcome counts reported after a validated batch commits.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BatchCommitSummary {
    /// Number of upsert operations applied.
    pub upserted: usize,
    /// Number of delete operations that removed an existing record.
    pub deleted: usize,
}

/// Stages `upsert` and `delete` operations against a [`RecordIndex`],
/// validating duplicate IDs and optional caller predicates before applying
/// any mutation so rejected batches leave the index completely unchanged.
#[derive(Debug)]
pub struct SearchBatchTransaction<'a, T> {
    index: &'a mut RecordIndex<T>,
    ops: Vec<BatchOp<T>>,
}

impl<'a, T> SearchBatchTransaction<'a, T> {
    /// Starts an empty staged batch against `index`.
    #[must_use]
    pub const fn new(index: &'a mut RecordIndex<T>) -> Self {
        Self {
            index,
            ops: Vec::new(),
        }
    }

    /// Number of currently staged operations.
    #[must_use]
    pub fn len(&self) -> usize {
        self.ops.len()
    }

    /// Returns `true` when no operations are staged.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.ops.is_empty()
    }

    /// Stages an insert or replacement for `id`.
    pub fn upsert(&mut self, id: u64, record: T, text: impl Into<String>) -> &mut Self {
        self.ops.push(BatchOp::Upsert {
            id,
            record,
            text: text.into(),
        });
        self
    }

    /// Stages a deletion for `id`.
    pub fn delete(&mut self, id: u64) -> &mut Self {
        self.ops.push(BatchOp::Delete { id });
        self
    }

    /// Discards all staged operations without modifying the index.
    pub fn rollback(self) {
        drop(self.ops);
    }

    /// Validates that no record ID appears more than once, then commits all
    /// staged operations atomically.
    ///
    /// # Errors
    /// Returns [`BatchCommitError`] preserving `ops` if duplicate IDs exist.
    pub fn commit(self) -> Result<BatchCommitSummary, BatchCommitError<T>> {
        self.commit_with(|_, _, _| Ok(()))
    }

    /// Validates duplicate IDs and runs `validate(op_index, op, existing_record)`
    /// on every staged operation before committing any mutation.
    ///
    /// # Errors
    /// Returns [`BatchCommitError`] preserving `ops` without mutating the index
    /// if duplicate IDs exist or `validate` returns `Err`.
    pub fn commit_with<F>(self, mut validate: F) -> Result<BatchCommitSummary, BatchCommitError<T>>
    where
        F: FnMut(usize, &BatchOp<T>, Option<&T>) -> Result<(), String>,
    {
        let mut seen = BTreeSet::new();
        for op in &self.ops {
            let id = op.id();
            if !seen.insert(id) {
                return Err(BatchCommitError {
                    error: BatchError::DuplicateId { id },
                    ops: self.ops,
                });
            }
        }

        for (index, op) in self.ops.iter().enumerate() {
            let id = op.id();
            if let Err(reason) = validate(index, op, self.index.get(id)) {
                return Err(BatchCommitError {
                    error: BatchError::ValidationRejected { index, id, reason },
                    ops: self.ops,
                });
            }
        }

        let mut upserted: usize = 0;
        let mut deleted: usize = 0;
        for op in self.ops {
            match op {
                BatchOp::Upsert { id, record, text } => {
                    self.index.replace(id, record, &text);
                    upserted = upserted.saturating_add(1);
                }
                BatchOp::Delete { id } => {
                    if self.index.remove(id).is_some() {
                        deleted = deleted.saturating_add(1);
                    }
                }
            }
        }
        Ok(BatchCommitSummary { upserted, deleted })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::num::NonZeroUsize;

    #[test]
    fn commits_valid_upserts_and_deletes_and_counts_actual_removals() {
        let mut index = RecordIndex::default();
        index.replace(1, 10_i32, "alpha");
        index.replace(2, 20_i32, "beta");

        let mut tx = SearchBatchTransaction::new(&mut index);
        assert!(tx.is_empty());
        tx.upsert(2, 25, "beta updated")
            .upsert(3, 30, "gamma")
            .delete(1)
            .delete(99);
        assert_eq!(tx.len(), 4);

        let summary = tx.commit().unwrap();
        assert_eq!(
            summary,
            BatchCommitSummary {
                upserted: 2,
                deleted: 1,
            }
        );
        assert_eq!(index.get(1), None);
        assert_eq!(index.get(2), Some(&25));
        assert_eq!(index.get(3), Some(&30));
        assert_eq!(index.page("alpha", 0, NonZeroUsize::MIN), (0, vec![]));
        assert_eq!(index.page("updated", 0, NonZeroUsize::MIN), (1, vec![2]));
    }

    #[test]
    fn rejects_duplicate_ids_without_partial_mutation_and_returns_ops() {
        let mut index = RecordIndex::default();
        index.replace(1, "original", "initial");

        let mut tx = SearchBatchTransaction::new(&mut index);
        tx.upsert(2, "staged", "fresh");
        tx.upsert(1, "overwrite", "changed");
        tx.delete(2);

        let err = tx.commit().unwrap_err();
        assert_eq!(err.error, BatchError::DuplicateId { id: 2 });
        assert_eq!(err.ops.len(), 3);
        assert_eq!(index.get(1), Some(&"original"));
        assert_eq!(index.get(2), None);
    }

    #[test]
    fn predicate_failure_leaves_index_untouched_and_supports_rollback() {
        let mut index = RecordIndex::default();
        index.replace(1, 100_i32, "locked item");

        let mut tx = SearchBatchTransaction::new(&mut index);
        tx.upsert(2, 50, "new item");
        tx.delete(1);
        let err = tx
            .commit_with(|_, op, existing| match (op, existing) {
                (BatchOp::Delete { .. }, Some(&value)) if value >= 100 => {
                    Err("cannot delete high-value record".to_owned())
                }
                _ => Ok(()),
            })
            .unwrap_err();
        assert_eq!(
            err.error,
            BatchError::ValidationRejected {
                index: 1,
                id: 1,
                reason: "cannot delete high-value record".to_owned(),
            }
        );
        assert_eq!(err.ops.len(), 2);
        assert_eq!(index.get(1), Some(&100));
        assert_eq!(index.get(2), None);

        let mut discarded = SearchBatchTransaction::new(&mut index);
        discarded.upsert(3, 1, "temp");
        discarded.rollback();
        assert_eq!(index.get(3), None);
    }
}
