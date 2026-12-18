//! Deterministic capped exponential backoff in ticks.

use std::fmt;

/// Invalid backoff configuration.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BackoffError {
    /// The initial delay must be positive.
    ZeroInitialDelay,
    /// The maximum delay must be at least the initial delay.
    MaximumBelowInitial,
}

impl fmt::Display for BackoffError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ZeroInitialDelay => formatter.write_str("initial delay must be positive"),
            Self::MaximumBelowInitial => {
                formatter.write_str("maximum delay is below initial delay")
            }
        }
    }
}

impl std::error::Error for BackoffError {}

/// A delay schedule with no jitter and a fixed upper bound.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Backoff {
    initial_ticks: u64,
    max_ticks: u64,
}

impl Backoff {
    /// Creates a schedule using two positive delays in ticks.
    ///
    /// # Errors
    ///
    /// Returns an error if the initial delay is zero or the maximum is less
    /// than the initial delay.
    pub fn new(initial_ticks: u64, max_ticks: u64) -> Result<Self, BackoffError> {
        if initial_ticks == 0 {
            return Err(BackoffError::ZeroInitialDelay);
        }
        if max_ticks < initial_ticks {
            return Err(BackoffError::MaximumBelowInitial);
        }
        Ok(Self {
            initial_ticks,
            max_ticks,
        })
    }

    /// Returns `min(initial_ticks * 2^retry_index, max_ticks)` without overflow.
    ///
    /// The first retry has index zero. This computes a delay only.
    #[must_use]
    pub fn delay_ticks(&self, retry_index: u32) -> u64 {
        2_u64
            .checked_pow(retry_index)
            .and_then(|multiplier| self.initial_ticks.checked_mul(multiplier))
            .map_or(self.max_ticks, |delay| delay.min(self.max_ticks))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_invalid_delays() {
        assert_eq!(Backoff::new(0, 50), Err(BackoffError::ZeroInitialDelay));
        assert_eq!(Backoff::new(20, 19), Err(BackoffError::MaximumBelowInitial));
    }

    #[test]
    fn doubles_delay_until_maximum() {
        let backoff = Backoff::new(10, 75).expect("initial delay is positive and within cap");
        let delays: Vec<_> = (0..6).map(|index| backoff.delay_ticks(index)).collect();
        assert_eq!(delays, [10, 20, 40, 75, 75, 75]);
        assert_eq!(backoff.delay_ticks(u32::MAX), 75);
    }

    #[test]
    fn equal_initial_and_maximum_keep_delay_constant() {
        let flat = Backoff::new(25, 25).expect("initial delay is positive and within cap");
        assert_eq!(flat.delay_ticks(0), 25);
        assert_eq!(flat.delay_ticks(1), 25);
    }

    #[test]
    fn maximum_backoff_saturates_without_overflow() {
        let full_range =
            Backoff::new(1, u64::MAX).expect("initial delay is positive and within cap");
        assert_eq!(full_range.delay_ticks(63), 0x8000_0000_0000_0000);
        assert_eq!(full_range.delay_ticks(64), u64::MAX);
        let large_initial = Backoff::new(0x8000_0000_0000_0000, u64::MAX)
            .expect("initial delay is positive and within cap");
        assert_eq!(large_initial.delay_ticks(1), u64::MAX);
    }
}
