//! Evaluate rules and retain diagnostic-based quarantine.

use crate::quarantined_rows::{RowQuarantine, quarantined_rows};
use crate::row_rule_issues::{RuleIssue, row_rule_issues};
/// Complete local validation and partition result.
#[derive(Debug, PartialEq, Eq)]
pub struct RuleQuarantine<'a, T, E> {
    /// Accepted and quarantined source rows.
    pub rows: RowQuarantine<'a, T>,
    /// Every row-rule failure.
    pub issues: Vec<RuleIssue<E>>,
}
/// Evaluates all rules and partitions affected rows.
///
/// # Errors
/// Reports an out-of-range diagnostic coordinate.
pub fn rule_quarantine<'a, T, R, E>(
    rows: &'a [T],
    rules: &[R],
    check: impl FnMut(&T, &R) -> Result<(), E>,
) -> Result<RuleQuarantine<'a, T, E>, usize> {
    let issues = row_rule_issues(rows, rules, check);
    let positions: Vec<_> = issues.iter().map(|issue| issue.row).collect();
    Ok(RuleQuarantine {
        rows: quarantined_rows(rows, &positions)?,
        issues,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retains_multiple_failures_and_each_rejected_row_once() {
        let result = rule_quarantine(&[1, 5], &[2, 3], |row, min| {
            if row >= min { Ok(()) } else { Err(*min) }
        })
        .expect("source coordinates valid");
        assert_eq!(
            result.rows,
            RowQuarantine {
                clean: vec![(1, &5)],
                rejected: vec![(0, &1)]
            }
        );
        assert_eq!(
            result.issues,
            vec![
                RuleIssue {
                    row: 0,
                    rule: 0,
                    error: 2
                },
                RuleIssue {
                    row: 0,
                    rule: 1,
                    error: 3
                }
            ]
        );
    }

    #[test]
    fn no_rules_preserves_every_row() {
        let result =
            rule_quarantine(&[1], &[] as &[u8], |_, _| Err(())).expect("source coordinates valid");
        assert_eq!(result.rows.clean, vec![(0, &1)]);
        assert_eq!(result.issues, Vec::<RuleIssue<()>>::new());
    }

    #[test]
    fn all_rules_pass_without_rejections() {
        let result = rule_quarantine(
            &[2],
            &[2],
            |row, min| if row >= min { Ok(()) } else { Err(()) },
        )
        .expect("source coordinates valid");
        assert_eq!(result.rows.rejected, Vec::<(usize, &i32)>::new());
    }
}
