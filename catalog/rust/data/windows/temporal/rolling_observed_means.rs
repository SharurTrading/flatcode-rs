//! Coverage-gated means of observed samples.

use crate::rolling_missing::rolling_missing;
use std::num::NonZeroUsize;
/// Invalid coverage threshold or arithmetic failure.
#[derive(Debug, PartialEq, Eq)]
pub enum MeanWindowError {
    /// Threshold exceeds window size.
    Threshold,
    /// Sum or mean exceeds its supported range.
    Overflow,
}
/// Computes floor mean of present measurements in sufficiently observed windows.
///
/// # Errors
/// Rejects impossible coverage thresholds or unrepresentable arithmetic.
pub fn rolling_observed_means(
    items: &[Option<u64>],
    width: NonZeroUsize,
    min_observed: NonZeroUsize,
) -> Result<Vec<Option<u64>>, MeanWindowError> {
    if min_observed > width {
        return Err(MeanWindowError::Threshold);
    }
    let coverage = rolling_missing(items, width);
    items
        .windows(width.get())
        .zip(coverage)
        .map(|(window, (observed, _))| {
            if observed < min_observed.get() {
                return Ok(None);
            }
            let total = window.iter().flatten().try_fold(0_u128, |sum, &value| {
                sum.checked_add(u128::from(value))
                    .ok_or(MeanWindowError::Overflow)
            })?;
            let mean = total
                .checked_div(observed as u128)
                .ok_or(MeanWindowError::Overflow)?;
            Ok(Some(
                u64::try_from(mean).map_err(|_| MeanWindowError::Overflow)?,
            ))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn suppresses_missing_window_and_floors_mean() {
        let width = NonZeroUsize::new(2).expect("positive width");
        assert_eq!(
            rolling_observed_means(&[Some(3), None, Some(8), Some(9)], width, width),
            Ok(vec![None, None, Some(8)])
        );
    }

    #[test]
    fn widened_sum_handles_maximum_samples() {
        let width = NonZeroUsize::new(2).expect("positive width");
        assert_eq!(
            rolling_observed_means(&[Some(u64::MAX), Some(u64::MAX)], width, width),
            Ok(vec![Some(u64::MAX)])
        );
    }

    #[test]
    fn impossible_threshold_is_rejected() {
        assert_eq!(
            rolling_observed_means(
                &[],
                NonZeroUsize::MIN,
                NonZeroUsize::new(2).expect("positive count")
            ),
            Err(MeanWindowError::Threshold)
        );
    }
}
