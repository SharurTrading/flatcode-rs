//! Conditional presence validation.

/// Finds rows that activate a condition but fail the associated presence check.
#[must_use]
pub fn required_when<T>(
    rows: &[T],
    mut applies: impl FnMut(&T) -> bool,
    mut present: impl FnMut(&T) -> bool,
) -> Vec<usize> {
    rows.iter()
        .enumerate()
        .filter_map(|(position, row)| (applies(row) && !present(row)).then_some(position))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reports_only_applicable_missing_fields() {
        let orders = [(true, None), (false, None), (true, Some("tracking"))];
        assert_eq!(
            required_when(&orders, |row| row.0, |row| row.1.is_some()),
            vec![0]
        );
    }

    #[test]
    fn does_not_evaluate_inapplicable_presence() {
        let mut calls = 0_u8;
        assert_eq!(
            required_when(
                &[false],
                |r| *r,
                |_| {
                    calls = calls.saturating_add(1);
                    false
                }
            ),
            Vec::new()
        );
        assert_eq!(calls, 0);
    }

    #[test]
    fn empty_rows_do_not_trigger_condition() {
        assert_eq!(required_when(&[] as &[u8], |_| true, |_| false), Vec::new());
    }
}
