//! Reconcile heterogeneous unique-keyed slices using caller payload projections.
//!
//! ```rust
//! use app_components::record_reconciliation::reconcile_records;
//!
//! let source = [(1, "alpha"), (2, "beta"), (3, "gamma")];
//! let target = [(1, "alpha"), (2, "BETA"), (4, "delta")];
//! let diff = reconcile_records(&source, &target, |r| r.0, |r| r.0, |r| r.1, |r| r.1);
//! assert!(matches!(
//!     diff,
//!     Ok(d) if d.unchanged.len() == 1
//!         && d.changed.len() == 1
//!         && d.only_left.len() == 1
//!         && d.only_right.len() == 1
//! ));
//! ```

use crate::unique_key_index::{DuplicatePosition, unique_key_index};
use std::{error::Error, fmt};

/// Duplicate-key failure identifying which input side violated uniqueness.
#[derive(Debug, PartialEq, Eq)]
pub enum ReconcileError {
    /// Left collection contained a repeated key.
    LeftDuplicate(DuplicatePosition),
    /// Right collection contained a repeated key.
    RightDuplicate(DuplicatePosition),
}

impl fmt::Display for ReconcileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::LeftDuplicate(dup) => write!(
                f,
                "duplicate key in left input at positions {} and {}",
                dup.first, dup.repeated
            ),
            Self::RightDuplicate(dup) => write!(
                f,
                "duplicate key in right input at positions {} and {}",
                dup.first, dup.repeated
            ),
        }
    }
}

impl Error for ReconcileError {}

/// Ordered reconciliation report produced by [`reconcile_records`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReconciliationDiff<'a, K, L, R> {
    /// Keys present in both inputs with equal payloads.
    pub unchanged: Vec<(K, &'a L, &'a R)>,
    /// Keys present in both inputs with differing payloads.
    pub changed: Vec<(K, &'a L, &'a R)>,
    /// Keys present only in the left input.
    pub only_left: Vec<(K, &'a L)>,
    /// Keys present only in the right input.
    pub only_right: Vec<(K, &'a R)>,
}

/// Aligns two unique-keyed slices (allowing distinct `L` and `R` types) in
/// ascending key order without cloning keys, classifying each key as unchanged,
/// changed, left-only or right-only.
///
/// # Errors
/// Returns [`ReconcileError`] if either side contains duplicate keys. Left
/// duplicates are checked before right duplicates.
pub fn reconcile_records<'a, L, R, K: Ord, P: Eq>(
    left: &'a [L],
    right: &'a [R],
    left_key: impl FnMut(&L) -> K,
    right_key: impl FnMut(&R) -> K,
    mut left_payload: impl FnMut(&'a L) -> P,
    mut right_payload: impl FnMut(&'a R) -> P,
) -> Result<ReconciliationDiff<'a, K, L, R>, ReconcileError> {
    let left_idx = unique_key_index(left, left_key).map_err(ReconcileError::LeftDuplicate)?;
    let mut right_idx =
        unique_key_index(right, right_key).map_err(ReconcileError::RightDuplicate)?;

    let mut unchanged = Vec::new();
    let mut changed = Vec::new();
    let mut only_left = Vec::new();

    for (key, li) in left_idx {
        let l = &left[li];
        if let Some(ri) = right_idx.remove(&key) {
            let r = &right[ri];
            if left_payload(l) == right_payload(r) {
                unchanged.push((key, l, r));
            } else {
                changed.push((key, l, r));
            }
        } else {
            only_left.push((key, l));
        }
    }

    let only_right = right_idx
        .into_iter()
        .map(|(key, ri)| (key, &right[ri]))
        .collect();

    Ok(ReconciliationDiff {
        unchanged,
        changed,
        only_left,
        only_right,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_heterogeneous_records_in_key_order_including_empty_inputs() {
        let left = [(3_u64, "c"), (1, "a"), (2, "b")];
        let right = [(4_u64, "d", true), (2, "B", false), (1, "a", true)];
        let diff = reconcile_records(&left, &right, |r| r.0, |r| r.0, |r| r.1, |r| r.1).unwrap();
        assert_eq!(diff.unchanged, vec![(1, &(1, "a"), &(1, "a", true))]);
        assert_eq!(diff.changed, vec![(2, &(2, "b"), &(2, "B", false))]);
        assert_eq!(diff.only_left, vec![(3, &(3, "c"))]);
        assert_eq!(diff.only_right, vec![(4, &(4, "d", true))]);

        let empty: [(u64, &str); 0] = [];
        let empty_diff =
            reconcile_records(&empty, &empty, |r| r.0, |r| r.0, |r| r.1, |r| r.1).unwrap();
        assert_eq!(empty_diff.unchanged, []);
        assert_eq!(empty_diff.changed, []);
        assert_eq!(empty_diff.only_left, []);
        assert_eq!(empty_diff.only_right, []);
    }

    #[test]
    fn reports_exact_duplicate_positions_checking_left_before_right() {
        let dup_left = [(1, "a"), (2, "x"), (1, "b")];
        let dup_right = [(9, "c"), (9, "d")];
        let ok = [(2, "c")];
        assert_eq!(
            reconcile_records(&dup_left, &dup_right, |r| r.0, |r| r.0, |r| r.1, |r| r.1),
            Err(ReconcileError::LeftDuplicate(DuplicatePosition {
                first: 0,
                repeated: 2
            }))
        );
        assert_eq!(
            reconcile_records(&ok, &dup_right, |r| r.0, |r| r.0, |r| r.1, |r| r.1),
            Err(ReconcileError::RightDuplicate(DuplicatePosition {
                first: 0,
                repeated: 1
            }))
        );
    }
}
