//! Dry-run import preview combining keyed reconciliation with per-row validation errors.
//!
//! ```rust
//! use app_components::import_dry_run_plan::import_dry_run_plan;
//!
//! let existing = [(1_u32, 10_i32), (2, 20)];
//! let incoming = [(2_u32, 25_i32), (3, -5), (4, 40)];
//! let report = import_dry_run_plan(
//!     &existing,
//!     &incoming,
//!     |row| row.0,
//!     |row| if row.1 < 0 { Err("negative") } else { Ok(()) },
//!     5,
//! );
//! assert!(matches!(
//!     report,
//!     Ok(plan)
//!         if !plan.can_commit
//!             && plan.insert_count == 1
//!             && plan.update_count == 1
//!             && plan.rejected_count == 1
//!             && plan.unchanged_count == 0
//!             && plan.missing_count == 1
//! ));
//! ```

use crate::reconcile_rows::{ReconcileError, reconcile_rows};
use std::collections::BTreeSet;

/// One rejected incoming row with its zero-based index in the incoming slice.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ImportDryRunError<E> {
    /// Zero-based position of the rejected row in `incoming`.
    pub row_index: usize,
    /// Validation error returned by the caller's validator.
    pub error: E,
}

/// Preview of reconciliation effects and validation failures before committing an import.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DryRunReport<'a, T, E> {
    /// `true` only when every incoming row passed validation.
    pub can_commit: bool,
    /// Count of valid incoming rows absent from `existing`.
    pub insert_count: usize,
    /// Count of valid incoming rows that differ from `existing`.
    pub update_count: usize,
    /// Count of valid incoming rows equal to `existing`.
    pub unchanged_count: usize,
    /// Count of `existing` rows absent from both valid and rejected incoming keys.
    pub missing_count: usize,
    /// Total count of incoming rows rejected by validation.
    pub rejected_count: usize,
    /// Valid incoming rows to insert, in ascending key order.
    pub inserts: Vec<&'a T>,
    /// Existing and valid incoming row pairs to update, in ascending key order.
    pub updates: Vec<(&'a T, &'a T)>,
    /// Valid incoming rows equal to existing records, in ascending key order.
    pub unchanged: Vec<&'a T>,
    /// Existing rows absent from both valid and rejected incoming keys, in ascending key order.
    pub missing: Vec<&'a T>,
    /// Up to `max_sample_errors` validation errors in incoming row order.
    pub sample_errors: Vec<ImportDryRunError<E>>,
}

/// Builds a dry-run preview combining validation failures with keyed reconciliation.
///
/// Rejected rows are never placed in `unchanged`, `inserts`, or `updates`. Existing
/// records whose incoming key was rejected are excluded from `missing` so a failed
/// update is not mistaken for a deletion candidate.
///
/// # Errors
/// Returns [`ReconcileError`] if `existing` contains duplicate keys or if valid
/// incoming rows contain duplicate keys.
pub fn import_dry_run_plan<'a, T: Eq, K: Ord, E>(
    existing: &'a [T],
    incoming: &'a [T],
    mut key: impl FnMut(&'a T) -> K,
    mut validate: impl FnMut(&'a T) -> Result<(), E>,
    max_sample_errors: usize,
) -> Result<DryRunReport<'a, T, E>, ReconcileError> {
    let existing_refs: Vec<&'a T> = existing.iter().collect();
    let mut valid_refs: Vec<&'a T> = Vec::new();
    let mut rejected_keys = BTreeSet::new();
    let mut sample_errors = Vec::new();
    let mut rejected_count = 0_usize;

    for (row_index, row) in incoming.iter().enumerate() {
        match validate(row) {
            Ok(()) => valid_refs.push(row),
            Err(error) => {
                rejected_count = rejected_count.saturating_add(1);
                rejected_keys.insert(key(row));
                if sample_errors.len() < max_sample_errors {
                    sample_errors.push(ImportDryRunError { row_index, error });
                }
            }
        }
    }

    let plan = reconcile_rows(&existing_refs, &valid_refs, |row| key(*row))?;
    let inserts: Vec<&'a T> = plan.inserts.into_iter().copied().collect();
    let updates: Vec<(&'a T, &'a T)> = plan
        .updates
        .into_iter()
        .map(|(old, new)| (*old, *new))
        .collect();
    let unchanged: Vec<&'a T> = plan.unchanged.into_iter().copied().collect();
    let missing: Vec<&'a T> = plan
        .missing
        .into_iter()
        .copied()
        .filter(|row| !rejected_keys.contains(&key(row)))
        .collect();

    Ok(DryRunReport {
        can_commit: rejected_count == 0,
        insert_count: inserts.len(),
        update_count: updates.len(),
        unchanged_count: unchanged.len(),
        missing_count: missing.len(),
        rejected_count,
        inserts,
        updates,
        unchanged,
        missing,
        sample_errors,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_rejected_rows_distinct_from_unchanged_and_missing() {
        let existing = [(1, "keep"), (2, "old"), (3, "gone"), (4, "same")];
        let incoming = [(1, "BAD"), (2, "new"), (4, "same"), (5, "add"), (6, "BAD")];
        let report = import_dry_run_plan(
            &existing,
            &incoming,
            |row| row.0,
            |row| {
                if row.1 == "BAD" {
                    Err("invalid")
                } else {
                    Ok(())
                }
            },
            1,
        )
        .expect("keys are unique");

        assert!(!report.can_commit);
        assert_eq!(report.insert_count, 1);
        assert_eq!(report.update_count, 1);
        assert_eq!(report.unchanged_count, 1);
        assert_eq!(report.missing_count, 1);
        assert_eq!(report.rejected_count, 2);
        assert_eq!(report.inserts, [&incoming[3]]);
        assert_eq!(report.updates, [(&existing[1], &incoming[1])]);
        assert_eq!(report.unchanged, [&incoming[2]]);
        assert_eq!(report.missing, [&existing[2]]);
        assert_eq!(
            report.sample_errors,
            [ImportDryRunError {
                row_index: 0,
                error: "invalid",
            }]
        );
    }

    #[test]
    fn allows_commit_when_all_rows_are_valid() {
        let existing = [(1, "a")];
        let incoming = [(1, "a"), (2, "b")];
        let report =
            import_dry_run_plan(&existing, &incoming, |row| row.0, |_| Ok::<(), &str>(()), 4)
                .expect("valid input");
        assert!(report.can_commit);
        assert_eq!(report.rejected_count, 0);
        assert_eq!(report.sample_errors, []);
        assert_eq!(report.unchanged_count, 1);
        assert_eq!(report.insert_count, 1);
    }

    #[test]
    fn propagates_duplicate_key_errors_from_reconcile_rows() {
        let existing = [(1, "a"), (1, "b")];
        let incoming = [(2, "c")];
        assert_eq!(
            import_dry_run_plan(&existing, &incoming, |r| r.0, |_| Ok::<(), ()>(()), 2),
            Err(ReconcileError::DuplicateExisting)
        );
        assert_eq!(
            import_dry_run_plan(
                &[(1, "a")],
                &[(2, "x"), (2, "y")],
                |r| r.0,
                |_| Ok::<(), ()>(()),
                2
            ),
            Err(ReconcileError::DuplicateIncoming)
        );
    }

    #[test]
    fn handles_empty_inputs_and_zero_error_sample_limit() {
        let empty: [(i32, &str); 0] = [];
        let report = import_dry_run_plan(&empty, &empty, |r| r.0, |_| Ok::<(), &str>(()), 0)
            .expect("empty input");
        assert!(report.can_commit);
        assert_eq!(report.inserts, [] as [&(i32, &str); 0]);
        assert_eq!(report.missing, [] as [&(i32, &str); 0]);

        let failing = [(1, "bad")];
        let report =
            import_dry_run_plan(&empty, &failing, |r| r.0, |_| Err("bad"), 0).expect("valid keys");
        assert!(!report.can_commit);
        assert_eq!(report.rejected_count, 1);
        assert_eq!(report.sample_errors, []);
    }
}
