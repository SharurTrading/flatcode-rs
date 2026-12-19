//! Mean absolute error for paired numeric predictions.

/// Invalid paired data.
#[derive(Debug, PartialEq, Eq)]
pub enum PairError {
    /// Actual and predicted lengths differ.
    Length,
    /// Arithmetic exceeded its range.
    Overflow,
}
/// Returns floor mean absolute error or absence for an empty series.
///
/// # Errors
/// Rejects differing lengths and arithmetic overflow.
pub fn mean_absolute_error(actual: &[u64], predicted: &[u64]) -> Result<Option<u64>, PairError> {
    if actual.len() != predicted.len() {
        return Err(PairError::Length);
    }
    if actual.is_empty() {
        return Ok(None);
    }
    let sum = actual
        .iter()
        .zip(predicted)
        .try_fold(0_u128, |sum, (&a, &p)| {
            sum.checked_add(u128::from(a.abs_diff(p)))
                .ok_or(PairError::Overflow)
        })?;
    let mean = sum
        .checked_div(actual.len() as u128)
        .ok_or(PairError::Overflow)?;
    Ok(Some(u64::try_from(mean).map_err(|_| PairError::Overflow)?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn handles_over_and_underestimates() {
        assert_eq!(mean_absolute_error(&[4, 8], &[2, 9]), Ok(Some(1)));
    }

    #[test]
    fn maximum_errors_do_not_wrap() {
        assert_eq!(
            mean_absolute_error(&[0, u64::MAX], &[u64::MAX, 0]),
            Ok(Some(u64::MAX))
        );
    }

    #[test]
    fn rejects_unpaired_data_and_preserves_absence() {
        assert_eq!(mean_absolute_error(&[1], &[]), Err(PairError::Length));
        assert_eq!(mean_absolute_error(&[], &[]), Ok(None));
    }
}
