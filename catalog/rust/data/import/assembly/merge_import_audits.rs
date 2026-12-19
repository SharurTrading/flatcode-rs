//! Validate completeness while merging import-worker results.

use crate::import_row_audit::RowAudit;
use crate::sequence_holes::{SequenceIssue, sequence_holes};
use std::collections::BTreeMap;
/// Error in supplied worker results.
#[derive(Debug, PartialEq, Eq)]
pub enum AuditMergeError {
    /// Repeated logical record number.
    Duplicate(u64),
    /// Declared span or supplied record is invalid.
    Sequence(SequenceIssue),
    /// First missing record.
    Missing(u64),
}
/// Merges worker results in record order and requires complete coverage.
///
/// # Errors
/// Rejects duplicate, missing or out-of-span records.
pub fn merge_import_audits<V, E>(
    first: u64,
    last: u64,
    audits: Vec<RowAudit<V, E>>,
) -> Result<RowAudit<V, E>, AuditMergeError> {
    let mut rows = BTreeMap::new();
    for audit in audits {
        for (number, result) in audit
            .accepted
            .into_iter()
            .map(|(n, v)| (n, Ok(v)))
            .chain(audit.rejected.into_iter().map(|(n, e)| (n, Err(e))))
        {
            if rows.insert(number, result).is_some() {
                return Err(AuditMergeError::Duplicate(number));
            }
        }
    }
    let observed: Vec<_> = rows.keys().copied().collect();
    if let Some(missing) = sequence_holes(first, last, &observed)
        .map_err(AuditMergeError::Sequence)?
        .first()
    {
        return Err(AuditMergeError::Missing(*missing.start()));
    }
    let mut result = RowAudit {
        accepted: Vec::new(),
        rejected: Vec::new(),
    };
    for (number, row) in rows {
        match row {
            Ok(value) => result.accepted.push((number, value)),
            Err(error) => result.rejected.push((number, error)),
        }
    }
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn restores_order_and_preserves_rejections() {
        assert_eq!(
            merge_import_audits(
                8,
                10,
                vec![
                    RowAudit {
                        accepted: vec![(10, 3)],
                        rejected: vec![]
                    },
                    RowAudit {
                        accepted: vec![(8, 1)],
                        rejected: vec![(9, "bad")]
                    }
                ]
            ),
            Ok(RowAudit {
                accepted: vec![(8, 1), (10, 3)],
                rejected: vec![(9, "bad")]
            })
        );
    }

    #[test]
    fn rejects_record_accepted_and_rejected_twice() {
        assert_eq!(
            merge_import_audits(
                7,
                7,
                vec![RowAudit {
                    accepted: vec![(7, 1)],
                    rejected: vec![(7, "bad")]
                }]
            ),
            Err(AuditMergeError::Duplicate(7))
        );
    }

    #[test]
    fn detects_missing_and_out_of_span() {
        assert_eq!(
            merge_import_audits(
                8,
                9,
                vec![RowAudit {
                    accepted: vec![(9, 1)],
                    rejected: Vec::<(u64, ())>::new()
                }]
            ),
            Err(AuditMergeError::Missing(8))
        );
        assert!(matches!(
            merge_import_audits(
                8,
                9,
                vec![RowAudit {
                    accepted: vec![(10, 1)],
                    rejected: Vec::<(u64, ())>::new()
                }]
            ),
            Err(AuditMergeError::Sequence(_))
        ));
    }
}
