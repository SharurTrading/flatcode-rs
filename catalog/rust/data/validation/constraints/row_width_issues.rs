//! Shape diagnostics for tabular input.

/// A row deviating from the declared width.
#[derive(Debug, PartialEq, Eq)]
pub struct RowWidthIssue {
    /// Input row position.
    pub row: usize,
    /// Observed column count.
    pub actual: usize,
    /// Required column count.
    pub expected: usize,
}
/// Reports all width mismatches in input order.
#[must_use]
pub fn row_width_issues<T>(rows: &[Vec<T>], expected: usize) -> Vec<RowWidthIssue> {
    rows.iter()
        .enumerate()
        .filter_map(|(row, fields)| {
            (fields.len() != expected).then_some(RowWidthIssue {
                row,
                actual: fields.len(),
                expected,
            })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reports_short_and_long_rows() {
        assert_eq!(
            row_width_issues(&[vec![1], vec![1, 2], vec![1, 2, 3]], 2),
            vec![
                RowWidthIssue {
                    row: 0,
                    actual: 1,
                    expected: 2
                },
                RowWidthIssue {
                    row: 2,
                    actual: 3,
                    expected: 2
                }
            ]
        );
    }

    #[test]
    fn accepts_zero_width_rows() {
        assert_eq!(row_width_issues(&[Vec::<u8>::new()], 0), Vec::new());
    }

    #[test]
    fn empty_table_has_no_diagnostics() {
        assert_eq!(row_width_issues(&[] as &[Vec<u8>], 4), Vec::new());
    }
}
