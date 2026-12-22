//! AIMD-adapted batch size: additive increase on success, halving on failure.

use std::fmt;

/// Invalid adaptive batch-size configuration.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AdaptiveBatchConfigError {
    /// The minimum batch size must be at least one.
    ZeroMin,
    /// The increase step must be at least one.
    ZeroStep,
    /// The initial size must lie between the minimum and maximum, inclusive.
    InitialOutOfRange,
}

impl fmt::Display for AdaptiveBatchConfigError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ZeroMin => formatter.write_str("minimum batch size must be positive"),
            Self::ZeroStep => formatter.write_str("increase step must be positive"),
            Self::InitialOutOfRange => {
                formatter.write_str("initial batch size must be between minimum and maximum")
            }
        }
    }
}

impl std::error::Error for AdaptiveBatchConfigError {}

/// A batch-size limit adapted by additive increase / multiplicative decrease.
///
/// Each successful batch grows the size by the configured step, capped at
/// the maximum, so a healthy consumer is probed gently. Each failure halves
/// the size, floored at the minimum, so an overloaded consumer is relieved
/// quickly. The caller defines what counts as success or failure and reads
/// [`current`](AdaptiveBatchSize::current) before forming each batch.
///
/// ```
/// use app_components::adaptive_batch_size::AdaptiveBatchSize;
/// let mut size = AdaptiveBatchSize::new(2, 16, 4, 2)?;
/// assert_eq!(size.record_success(), 6);
/// assert_eq!(size.record_failure(), 3);
/// assert_eq!(size.current(), 3);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AdaptiveBatchSize {
    min: usize,
    max: usize,
    increase_step: usize,
    current: usize,
}

impl AdaptiveBatchSize {
    /// Creates an adaptive size starting at `initial`.
    ///
    /// # Errors
    /// Returns an error if `min` or `increase_step` is zero, or if
    /// `initial` is outside `min..=max` (which also rejects `min > max`).
    pub fn new(
        min: usize,
        max: usize,
        initial: usize,
        increase_step: usize,
    ) -> Result<Self, AdaptiveBatchConfigError> {
        if min == 0 {
            return Err(AdaptiveBatchConfigError::ZeroMin);
        }
        if increase_step == 0 {
            return Err(AdaptiveBatchConfigError::ZeroStep);
        }
        if initial < min || initial > max {
            return Err(AdaptiveBatchConfigError::InitialOutOfRange);
        }
        Ok(Self {
            min,
            max,
            increase_step,
            current: initial,
        })
    }

    /// Returns the batch size to use for the next batch.
    #[must_use]
    pub const fn current(&self) -> usize {
        self.current
    }

    /// Returns the configured minimum batch size.
    #[must_use]
    pub const fn min(&self) -> usize {
        self.min
    }

    /// Returns the configured maximum batch size.
    #[must_use]
    pub const fn max(&self) -> usize {
        self.max
    }

    /// Grows the size by the increase step, capped at the maximum.
    ///
    /// Returns the new current size.
    pub fn record_success(&mut self) -> usize {
        self.current = self
            .current
            .saturating_add(self.increase_step)
            .min(self.max);
        self.current
    }

    /// Halves the size, floored at the minimum.
    ///
    /// A current size of one (with minimum one) stays at one. Returns the
    /// new current size.
    pub fn record_failure(&mut self) -> usize {
        let halved = self.current.checked_div(2).unwrap_or(self.min);
        self.current = halved.max(self.min);
        self.current
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_zero_minimum() {
        assert_eq!(
            AdaptiveBatchSize::new(0, 10, 1, 1),
            Err(AdaptiveBatchConfigError::ZeroMin)
        );
    }

    #[test]
    fn rejects_zero_increase_step() {
        assert_eq!(
            AdaptiveBatchSize::new(1, 10, 1, 0),
            Err(AdaptiveBatchConfigError::ZeroStep)
        );
    }

    #[test]
    fn rejects_initial_outside_the_range() {
        assert_eq!(
            AdaptiveBatchSize::new(2, 10, 1, 1),
            Err(AdaptiveBatchConfigError::InitialOutOfRange)
        );
        assert_eq!(
            AdaptiveBatchSize::new(2, 10, 11, 1),
            Err(AdaptiveBatchConfigError::InitialOutOfRange)
        );
        assert_eq!(
            AdaptiveBatchSize::new(10, 2, 5, 1),
            Err(AdaptiveBatchConfigError::InitialOutOfRange)
        );
    }

    #[test]
    fn success_grows_by_the_step() {
        let mut size = AdaptiveBatchSize::new(1, 100, 10, 3).expect("valid configuration");
        assert_eq!(size.current(), 10);
        assert_eq!(size.min(), 1);
        assert_eq!(size.max(), 100);
        assert_eq!(size.record_success(), 13);
        assert_eq!(size.record_success(), 16);
    }

    #[test]
    fn success_is_capped_at_the_maximum() {
        let mut size = AdaptiveBatchSize::new(1, 12, 10, 5).expect("valid configuration");
        assert_eq!(size.record_success(), 12);
        assert_eq!(size.record_success(), 12);
    }

    #[test]
    fn failure_halves_the_size() {
        let mut size = AdaptiveBatchSize::new(1, 100, 20, 1).expect("valid configuration");
        assert_eq!(size.record_failure(), 10);
        assert_eq!(size.record_failure(), 5);
        assert_eq!(size.record_failure(), 2);
    }

    #[test]
    fn failure_is_floored_at_the_minimum() {
        let mut size = AdaptiveBatchSize::new(3, 100, 4, 1).expect("valid configuration");
        assert_eq!(size.record_failure(), 3);
        assert_eq!(size.record_failure(), 3);
        let mut single = AdaptiveBatchSize::new(1, 100, 1, 1).expect("valid configuration");
        assert_eq!(single.record_failure(), 1);
    }

    #[test]
    fn growth_recovers_after_a_failure() {
        let mut size = AdaptiveBatchSize::new(2, 16, 8, 2).expect("valid configuration");
        assert_eq!(size.record_failure(), 4);
        assert_eq!(size.record_success(), 6);
        assert_eq!(size.record_success(), 8);
    }
}
