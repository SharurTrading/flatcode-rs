//! Coverage-aware mean of held observations.

use crate::hold_integral::{IntegralError, hold_integral};
/// Returns floor weighted mean when enough time is covered.
///
/// # Errors
/// Propagates invalid integration inputs or arithmetic failure.
pub fn held_mean(
    samples: &[(u64, u64)],
    start: u64,
    end: u64,
    max_hold: u64,
    min_covered: u64,
) -> Result<Option<u64>, IntegralError> {
    let total = hold_integral(samples, start, end, max_hold)?;
    if total.covered == 0 || total.covered < min_covered {
        return Ok(None);
    }
    let mean = total
        .weighted
        .checked_div(u128::from(total.covered))
        .ok_or(IntegralError::Overflow)?;
    Ok(Some(
        u64::try_from(mean).map_err(|_| IntegralError::Overflow)?,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn weights_by_observed_duration() {
        assert_eq!(held_mean(&[(0, 2), (3, 8)], 0, 4, 5, 4), Ok(Some(3)));
    }

    #[test]
    fn suppresses_mean_for_insufficient_coverage() {
        assert_eq!(held_mean(&[(0, 4)], 0, 5, 2, 3), Ok(None));
        assert_eq!(held_mean(&[], 0, 5, 2, 0), Ok(None));
    }

    #[test]
    fn invalid_source_propagates() {
        assert_eq!(
            held_mean(&[(3, 1), (1, 2)], 0, 4, 5, 1),
            Err(IntegralError::Order)
        );
    }
}
