//! Extrapolate one additional equally spaced sample via the terminal finite differences of the observed sequence.

/// Extrapolate one additional equally spaced sample via the terminal finite differences of the observed sequence.
///
/// Produces the arithmetic extension implied by the observed finite-difference table, without assumptions about real future measurements.
#[must_use]
pub fn extrapolate_difference_next(samples: &[i64], max_cells: usize) -> Option<i128> {
    if samples.is_empty() {
        return None;
    }
    let rows = crate::finite_difference_rows::finite_difference_rows(samples, max_cells)?;
    rows.iter()
        .try_fold(0_i128, |sum, row| sum.checked_add(*row.last()?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extends_quadratic_and_linear_progressions() {
        assert_eq!(
            [
                extrapolate_difference_next(&[1, 4, 9, 16], 10),
                extrapolate_difference_next(&[1, 5, 9], 6)
            ],
            [Some(25), Some(13)]
        );
    }

    #[test]
    fn rejects_empty_or_over_budget_input() {
        assert_eq!(
            [
                extrapolate_difference_next(&[], 0),
                extrapolate_difference_next(&[1, 2, 3], 5)
            ],
            [None, None]
        );
    }
}
