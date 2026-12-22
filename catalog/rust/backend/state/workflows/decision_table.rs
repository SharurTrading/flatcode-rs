//! Ordered decision-table evaluation over plain function-pointer conditions.

/// One decision-table row: it matches when every condition holds.
///
/// Conditions are function pointers so a table can be a compile-time
/// constant. A row with no conditions matches every value and works as
/// a catch-all; place it last when using first-match evaluation.
#[derive(Debug)]
pub struct DecisionRow<T: 'static, R> {
    /// Conditions that must all hold for this row to match.
    pub conditions: &'static [fn(&T) -> bool],
    /// Outcome produced when this row matches.
    pub outcome: R,
}

impl<T: 'static, R> DecisionRow<T, R> {
    /// Creates a row from its conditions and outcome.
    #[must_use]
    pub const fn new(conditions: &'static [fn(&T) -> bool], outcome: R) -> Self {
        Self {
            conditions,
            outcome,
        }
    }

    /// Returns whether every condition holds for `value`.
    #[must_use]
    pub fn matches(&self, value: &T) -> bool {
        self.conditions.iter().all(|condition| condition(value))
    }
}

/// Returns the outcome of the first row whose conditions all hold.
///
/// Rows are tried in slice order, so earlier rows take precedence and a
/// trailing row with no conditions acts as the default. Returns `None`
/// when no row matches, including for an empty table.
///
/// ```
/// use app_components::decision_table::{DecisionRow, evaluate_first};
/// fn is_big(value: &i32) -> bool { *value > 10 }
/// let rows = [
///     DecisionRow::new(&[is_big], "big"),
///     DecisionRow::new(&[], "small"),
/// ];
/// assert_eq!(evaluate_first(&20, &rows), Some(&"big"));
/// assert_eq!(evaluate_first(&2, &rows), Some(&"small"));
/// ```
#[must_use]
pub fn evaluate_first<'row, T: 'static, R>(
    value: &T,
    rows: &'row [DecisionRow<T, R>],
) -> Option<&'row R> {
    rows.iter()
        .find(|row| row.matches(value))
        .map(|row| &row.outcome)
}

/// Returns the outcomes of every matching row, in table order.
///
/// Unlike [`evaluate_first`], evaluation does not stop at the first hit,
/// so a catch-all row contributes its outcome alongside any specific row.
#[must_use]
pub fn evaluate_all<'row, T: 'static, R>(
    value: &T,
    rows: &'row [DecisionRow<T, R>],
) -> Vec<&'row R> {
    rows.iter()
        .filter(|row| row.matches(value))
        .map(|row| &row.outcome)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_match_wins_in_table_order() {
        let rows = table();
        assert_eq!(evaluate_first(&Score(4), &rows), Some(&"positive even"));
        assert_eq!(evaluate_first(&Score(3), &rows), Some(&"positive"));
    }

    struct Score(i32);

    fn is_positive(value: &Score) -> bool {
        value.0 > 0
    }

    fn is_even(value: &Score) -> bool {
        value.0.checked_rem(2) == Some(0)
    }

    fn is_big(value: &Score) -> bool {
        value.0 > 100
    }

    fn table() -> Vec<DecisionRow<Score, &'static str>> {
        vec![
            DecisionRow::new(&[is_positive, is_even], "positive even"),
            DecisionRow::new(&[is_positive], "positive"),
            DecisionRow::new(&[is_big], "big"),
            DecisionRow::new(&[], "other"),
        ]
    }

    #[test]
    fn all_conditions_of_a_row_must_hold() {
        let rows = table();
        // -2 is even but not positive, so the first row must not match.
        assert_eq!(evaluate_first(&Score(-2), &rows), Some(&"other"));
        assert!(!rows.first().expect("table has rows").matches(&Score(-2)));
    }

    #[test]
    fn catch_all_row_matches_when_nothing_else_does() {
        let rows = table();
        assert_eq!(evaluate_first(&Score(-1), &rows), Some(&"other"));
        assert_eq!(evaluate_first(&Score(0), &rows), Some(&"other"));
    }

    #[test]
    fn no_match_returns_none_without_a_catch_all() {
        let rows = [DecisionRow::new(&[is_big], "big")];
        assert_eq!(evaluate_first(&Score(5), &rows), None);
        assert_eq!(evaluate_all(&Score(5), &rows), Vec::<&&str>::new());
    }

    #[test]
    fn empty_table_matches_nothing() {
        let rows: &[DecisionRow<Score, &str>] = &[];
        assert_eq!(evaluate_first(&Score(5), rows), None);
        assert_eq!(evaluate_all(&Score(5), rows), Vec::<&&str>::new());
    }

    #[test]
    fn evaluate_all_collects_every_match_in_order() {
        let rows = table();
        assert_eq!(
            evaluate_all(&Score(102), &rows),
            vec![&"positive even", &"positive", &"big", &"other"]
        );
        assert_eq!(evaluate_all(&Score(3), &rows), vec![&"positive", &"other"]);
        assert_eq!(evaluate_all(&Score(-3), &rows), vec![&"other"]);
    }
}
