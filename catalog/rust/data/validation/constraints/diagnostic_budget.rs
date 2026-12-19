//! Bounded diagnostic samples with complete counts.

use crate::row_rule_issues::RuleIssue;
use std::collections::{BTreeMap, BTreeSet};
/// Summary of all diagnostics alongside a bounded sample.
#[derive(Debug, PartialEq, Eq)]
pub struct DiagnosticBudget<'a, E> {
    /// First diagnostics up to the supplied limit.
    pub sample: &'a [RuleIssue<E>],
    /// Total diagnostics per rule.
    pub by_rule: BTreeMap<usize, usize>,
    /// Count of distinct affected rows.
    pub affected_rows: usize,
    /// Number of diagnostics omitted from the sample.
    pub omitted: usize,
}
/// Produces a complete count summary, retaining the first diagnostics.
#[must_use]
pub fn diagnostic_budget<E>(issues: &[RuleIssue<E>], limit: usize) -> DiagnosticBudget<'_, E> {
    let mut by_rule = BTreeMap::<usize, usize>::new();
    let mut rows = BTreeSet::new();
    for issue in issues {
        let count = by_rule.entry(issue.rule).or_default();
        *count = count.saturating_add(1);
        rows.insert(issue.row);
    }
    let (sample, omitted) = issues.split_at(limit.min(issues.len()));
    DiagnosticBudget {
        sample,
        by_rule,
        affected_rows: rows.len(),
        omitted: omitted.len(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::row_rule_issues::row_rule_issues;

    #[test]
    fn truncates_sample_without_truncating_counts() {
        let issues = row_rule_issues(&[1, 3], &[2, 4], |row, min| {
            if row >= min { Ok(()) } else { Err(*min) }
        });
        let report = diagnostic_budget(&issues, 1);
        assert_eq!(report.sample, &issues[..1]);
        assert_eq!(report.by_rule, BTreeMap::from([(0, 1), (1, 2)]));
        assert_eq!(report.affected_rows, 2);
        assert_eq!(report.omitted, 2);
    }

    #[test]
    fn zero_budget_still_counts_issues() {
        let issues = [RuleIssue {
            row: 1,
            rule: 2,
            error: "bad",
        }];
        let report = diagnostic_budget(&issues, 0);
        assert_eq!(report.sample, []);
        assert_eq!(report.omitted, 1);
        assert_eq!(report.affected_rows, 1);
    }

    #[test]
    fn empty_issues_are_complete() {
        assert_eq!(diagnostic_budget(&[] as &[RuleIssue<()>], 10).omitted, 0);
    }
}
