//! Evaluate independent row rules without losing secondary diagnostics.

/// A caller-defined rule failure in an input row.
#[derive(Debug, PartialEq, Eq)]
pub struct RuleIssue<E> {
    /// Original input position.
    pub row: usize,
    /// Position of the rule in the supplied rule list.
    pub rule: usize,
    /// Rule-specific diagnostic.
    pub error: E,
}
/// Evaluates each rule against each row and retains every failure.
#[must_use]
pub fn row_rule_issues<T, R, E>(
    rows: &[T],
    rules: &[R],
    mut check: impl FnMut(&T, &R) -> Result<(), E>,
) -> Vec<RuleIssue<E>> {
    let mut issues = Vec::new();
    for (row, value) in rows.iter().enumerate() {
        for (rule, definition) in rules.iter().enumerate() {
            if let Err(error) = check(value, definition) {
                issues.push(RuleIssue { row, rule, error });
            }
        }
    }
    issues
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn collects_multiple_rules_for_single_row() {
        assert_eq!(
            row_rule_issues(&[1, 3], &[2, 4], |row, min| if row >= min {
                Ok(())
            } else {
                Err(*min)
            }),
            vec![
                RuleIssue {
                    row: 0,
                    rule: 0,
                    error: 2
                },
                RuleIssue {
                    row: 0,
                    rule: 1,
                    error: 4
                },
                RuleIssue {
                    row: 1,
                    rule: 1,
                    error: 4
                }
            ]
        );
    }

    #[test]
    fn accepts_values_at_rule_boundary() {
        assert_eq!(
            row_rule_issues(&[2], &[2], |row, min| if row >= min {
                Ok(())
            } else {
                Err(())
            }),
            Vec::new()
        );
    }

    #[test]
    fn no_rules_never_calls_checker() {
        let mut called = false;
        let issues = row_rule_issues(&[2], &[] as &[u8], |_, _| {
            called = true;
            Err(())
        });
        assert_eq!(issues, Vec::new());
        assert!(!called);
    }
}
