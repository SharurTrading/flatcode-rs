//! Exactly one populated field among alternatives.

use std::collections::BTreeSet;
/// Invalid alternatives or missing source column.
#[derive(Debug, PartialEq, Eq)]
pub enum ExclusiveConfig {
    /// No alternatives or repeated column.
    Choices,
    /// A row lacks a chosen column.
    Width(usize),
}
/// Wrong population of a row's alternatives.
#[derive(Debug, PartialEq, Eq)]
pub struct ExclusiveIssue {
    /// Input row position.
    pub row: usize,
    /// Populated alternative columns.
    pub populated: Vec<usize>,
}
/// Identifies records without exactly one present alternative.
///
/// # Errors
/// Rejects empty or duplicate choices, or missing input columns.
pub fn exclusive_fields<T>(
    rows: &[Vec<Option<T>>],
    choices: &[usize],
) -> Result<Vec<ExclusiveIssue>, ExclusiveConfig> {
    if choices.is_empty() || choices.iter().collect::<BTreeSet<_>>().len() != choices.len() {
        return Err(ExclusiveConfig::Choices);
    }
    let mut issues = Vec::new();
    for (row, cells) in rows.iter().enumerate() {
        let mut populated = Vec::new();
        for &column in choices {
            if cells
                .get(column)
                .ok_or(ExclusiveConfig::Width(row))?
                .is_some()
            {
                populated.push(column);
            }
        }
        if populated.len() != 1 {
            issues.push(ExclusiveIssue { row, populated });
        }
    }
    Ok(issues)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reports_absent_and_conflicting_choices() {
        assert_eq!(
            exclusive_fields(
                &[
                    vec![None, None],
                    vec![Some(1), None],
                    vec![Some(1), Some(2)]
                ],
                &[0, 1]
            ),
            Ok(vec![
                ExclusiveIssue {
                    row: 0,
                    populated: vec![]
                },
                ExclusiveIssue {
                    row: 2,
                    populated: vec![0, 1]
                }
            ])
        );
    }

    #[test]
    fn rejects_invalid_choices() {
        assert_eq!(
            exclusive_fields(&[] as &[Vec<Option<u8>>], &[1, 1]),
            Err(ExclusiveConfig::Choices)
        );
        assert_eq!(
            exclusive_fields(&[] as &[Vec<Option<u8>>], &[]),
            Err(ExclusiveConfig::Choices)
        );
    }

    #[test]
    fn rejects_missing_columns() {
        assert_eq!(
            exclusive_fields(&[vec![Some(1)]], &[0, 1]),
            Err(ExclusiveConfig::Width(0))
        );
    }
}
