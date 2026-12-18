//! Deterministic capped exponential backoff in milliseconds.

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
    initial_ms: u64,
    max_ms: u64,
}

impl Backoff {
    /// Creates a schedule using two positive delays in milliseconds.
    ///
    /// # Errors
    ///
    /// Returns an error if the initial delay is zero or the maximum is less
    /// than the initial delay.
    pub fn new(initial_ms: u64, max_ms: u64) -> Result<Self, BackoffError> {
        if initial_ms == 0 {
            return Err(BackoffError::ZeroInitialDelay);
        }
        if max_ms < initial_ms {
            return Err(BackoffError::MaximumBelowInitial);
        }
        Ok(Self { initial_ms, max_ms })
    }

    /// Returns `min(initial_ms * 2^retry_index, max_ms)` without overflow.
    ///
    /// The first retry has index zero. This computes a delay only.
    #[must_use]
    pub fn delay_ms(&self, retry_index: u32) -> u64 {
        2_u64
            .checked_pow(retry_index)
            .and_then(|multiplier| self.initial_ms.checked_mul(multiplier))
            .map_or(self.max_ms, |delay| delay.min(self.max_ms))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn contract() {
        assert_eq!(Backoff::new(0, 50), Err(BackoffError::ZeroInitialDelay));
        assert_eq!(Backoff::new(20, 19), Err(BackoffError::MaximumBelowInitial));

        let backoff = Backoff::new(10, 75).unwrap();
        let delays: Vec<_> = (0..6).map(|index| backoff.delay_ms(index)).collect();
        assert_eq!(delays, [10, 20, 40, 75, 75, 75]);
        assert_eq!(backoff.delay_ms(u32::MAX), 75);

        let flat = Backoff::new(25, 25).unwrap();
        assert_eq!(flat.delay_ms(0), 25);
        assert_eq!(flat.delay_ms(1), 25);

        let full_range = Backoff::new(1, u64::MAX).unwrap();
        assert_eq!(full_range.delay_ms(63), 0x8000_0000_0000_0000);
        assert_eq!(full_range.delay_ms(64), u64::MAX);
        let large_initial = Backoff::new(0x8000_0000_0000_0000, u64::MAX).unwrap();
        assert_eq!(large_initial.delay_ms(1), u64::MAX);
    }
}
