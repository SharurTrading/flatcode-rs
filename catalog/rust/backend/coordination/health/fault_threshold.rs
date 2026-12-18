//! Classify sampled failures using an exact rational threshold.

use std::num::{NonZeroU64, NonZeroUsize};

use crate::rolling_failure_window::FailureCounts;

/// Sample-based health classification.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SampleHealth {
    /// Too few observations to classify.
    Insufficient,
    /// Failures remain below the configured threshold.
    Healthy,
    /// Failure ratio met or exceeded the threshold.
    Degraded,
}

/// Invalid sample counts or ratio threshold.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InvalidFaultRatio;

/// Compares recent sampled failures to an exact inclusive ratio threshold.
///
/// Uses widened integer cross multiplication rather than rounded percentages.
/// Requires a positive minimum sample count and numerator at most denominator.
///
/// # Errors
/// Returns an error for impossible counts or a threshold above one.
pub fn fault_threshold(
    counts: FailureCounts,
    minimum: NonZeroUsize,
    numerator: u64,
    denominator: NonZeroU64,
) -> Result<SampleHealth, InvalidFaultRatio> {
    if counts.failures > counts.total || numerator > denominator.get() {
        return Err(InvalidFaultRatio);
    }
    if counts.total < minimum.get() {
        return Ok(SampleHealth::Insufficient);
    }
    let failures = (counts.failures as u128).saturating_mul(u128::from(denominator.get()));
    let threshold = (counts.total as u128).saturating_mul(u128::from(numerator));
    Ok(if failures >= threshold {
        SampleHealth::Degraded
    } else {
        SampleHealth::Healthy
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_health_by_sample_size_and_failure_ratio() {
        let minimum_samples = NonZeroUsize::new(4).expect("nonzero test input");
        let denominator = NonZeroU64::new(4).expect("nonzero test input");
        let health = |total, failures| {
            fault_threshold(
                FailureCounts { total, failures },
                minimum_samples,
                1,
                denominator,
            )
        };
        assert_eq!(health(3, 3), Ok(SampleHealth::Insufficient));
        assert_eq!(health(4, 0), Ok(SampleHealth::Healthy));
        assert_eq!(health(4, 1), Ok(SampleHealth::Degraded));
        assert_eq!(health(8, 1), Ok(SampleHealth::Healthy));
        assert_eq!(health(4, 5), Err(InvalidFaultRatio));
        assert_eq!(
            fault_threshold(
                FailureCounts {
                    total: usize::MAX,
                    failures: usize::MAX
                },
                minimum_samples,
                u64::MAX,
                NonZeroU64::new(u64::MAX).expect("nonzero test input")
            ),
            Ok(SampleHealth::Degraded)
        );
    }
}
