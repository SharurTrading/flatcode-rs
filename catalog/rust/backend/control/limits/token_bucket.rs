//! Token bucket rate limiting with caller-supplied ticks.

use std::fmt;

/// Invalid token bucket configuration.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TokenBucketConfigError {
    /// Capacity must be positive.
    ZeroCapacity,
    /// Refill rate must be positive.
    ZeroRefill,
}

impl fmt::Display for TokenBucketConfigError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ZeroCapacity => formatter.write_str("token capacity must be positive"),
            Self::ZeroRefill => formatter.write_str("refill rate must be positive"),
        }
    }
}

impl std::error::Error for TokenBucketConfigError {}

/// A token bucket operation failed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TokenBucketError {
    /// The supplied tick precedes the last observed tick.
    ClockMovedBackward {
        /// Last tick the bucket observed.
        last_tick: u64,
        /// Tick supplied by the caller.
        now_tick: u64,
    },
    /// The cost can never fit in this bucket.
    CostExceedsCapacity {
        /// Tokens the caller requested.
        cost_tokens: u64,
        /// Bucket capacity in tokens.
        capacity_tokens: u64,
    },
}

impl fmt::Display for TokenBucketError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ClockMovedBackward { .. } => {
                formatter.write_str("token bucket clock moved backward")
            }
            Self::CostExceedsCapacity { .. } => {
                formatter.write_str("cost exceeds token bucket capacity")
            }
        }
    }
}

impl std::error::Error for TokenBucketError {}

/// A bucket that refills at a fixed rate and starts full.
///
/// The caller supplies nondecreasing ticks from one clock. Refill is lazy:
/// tokens accrue only when an operation observes a later tick.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TokenBucket {
    capacity_tokens: u64,
    refill_tokens_per_tick: u64,
    available_tokens: u64,
    last_tick: u64,
}

impl TokenBucket {
    /// Creates a full bucket at `now_tick`.
    ///
    /// # Errors
    /// Returns an error if capacity or refill rate is zero.
    pub fn new(
        capacity_tokens: u64,
        refill_tokens_per_tick: u64,
        now_tick: u64,
    ) -> Result<Self, TokenBucketConfigError> {
        if capacity_tokens == 0 {
            return Err(TokenBucketConfigError::ZeroCapacity);
        }
        if refill_tokens_per_tick == 0 {
            return Err(TokenBucketConfigError::ZeroRefill);
        }
        Ok(Self {
            capacity_tokens,
            refill_tokens_per_tick,
            available_tokens: capacity_tokens,
            last_tick: now_tick,
        })
    }

    /// Refills up to `now_tick`, then deducts `cost_tokens` if available.
    ///
    /// Returns `Ok(false)` without deducting when tokens are insufficient.
    /// A zero cost always succeeds.
    ///
    /// # Errors
    /// Returns an error without changing state if the clock moved backward
    /// or the cost exceeds capacity.
    pub fn try_acquire(
        &mut self,
        cost_tokens: u64,
        now_tick: u64,
    ) -> Result<bool, TokenBucketError> {
        if cost_tokens > self.capacity_tokens {
            return Err(TokenBucketError::CostExceedsCapacity {
                cost_tokens,
                capacity_tokens: self.capacity_tokens,
            });
        }
        self.refill(now_tick)?;
        if self.available_tokens >= cost_tokens {
            self.available_tokens = self.available_tokens.saturating_sub(cost_tokens);
            Ok(true)
        } else {
            Ok(false)
        }
    }

    /// Refills up to `now_tick` and reports the available tokens.
    ///
    /// # Errors
    /// Returns an error without changing state if the clock moved backward.
    pub fn available_tokens(&mut self, now_tick: u64) -> Result<u64, TokenBucketError> {
        self.refill(now_tick)?;
        Ok(self.available_tokens)
    }

    /// Returns the bucket capacity in tokens.
    #[must_use]
    pub const fn capacity_tokens(&self) -> u64 {
        self.capacity_tokens
    }

    fn refill(&mut self, now_tick: u64) -> Result<(), TokenBucketError> {
        if now_tick < self.last_tick {
            return Err(TokenBucketError::ClockMovedBackward {
                last_tick: self.last_tick,
                now_tick,
            });
        }
        let elapsed_ticks = now_tick.saturating_sub(self.last_tick);
        // Saturating refill keeps extreme elapsed spans capped, not wrapped.
        let gained = elapsed_ticks.saturating_mul(self.refill_tokens_per_tick);
        self.available_tokens = self
            .available_tokens
            .saturating_add(gained)
            .min(self.capacity_tokens);
        self.last_tick = now_tick;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_zero_capacity_or_refill() {
        assert_eq!(
            TokenBucket::new(0, 1, 0),
            Err(TokenBucketConfigError::ZeroCapacity)
        );
        assert_eq!(
            TokenBucket::new(10, 0, 0),
            Err(TokenBucketConfigError::ZeroRefill)
        );
    }

    #[test]
    fn starts_full_and_deducts_cost() {
        let mut bucket = TokenBucket::new(10, 1, 0).expect("valid config");
        assert_eq!(bucket.try_acquire(4, 0), Ok(true));
        assert_eq!(bucket.available_tokens(0), Ok(6));
    }

    #[test]
    fn insufficient_tokens_return_false_without_deducting() {
        let mut bucket = TokenBucket::new(5, 1, 0).expect("valid config");
        assert_eq!(bucket.try_acquire(5, 0), Ok(true));
        assert_eq!(bucket.try_acquire(1, 0), Ok(false));
        assert_eq!(bucket.available_tokens(0), Ok(0));
    }

    #[test]
    fn refills_by_elapsed_ticks_capped_at_capacity() {
        let mut bucket = TokenBucket::new(10, 2, 0).expect("valid config");
        assert_eq!(bucket.try_acquire(10, 0), Ok(true));
        assert_eq!(bucket.available_tokens(3), Ok(6));
        assert_eq!(bucket.available_tokens(100), Ok(10));
    }

    #[test]
    fn backward_clock_errors_without_changing_state() {
        let mut bucket = TokenBucket::new(10, 1, 5).expect("valid config");
        assert_eq!(
            bucket.try_acquire(1, 4),
            Err(TokenBucketError::ClockMovedBackward {
                last_tick: 5,
                now_tick: 4
            })
        );
        assert_eq!(bucket.available_tokens(5), Ok(10));
    }

    #[test]
    fn cost_above_capacity_errors_without_changing_state() {
        let mut bucket = TokenBucket::new(10, 1, 0).expect("valid config");
        assert_eq!(
            bucket.try_acquire(11, 0),
            Err(TokenBucketError::CostExceedsCapacity {
                cost_tokens: 11,
                capacity_tokens: 10
            })
        );
        assert_eq!(bucket.available_tokens(0), Ok(10));
    }

    #[test]
    fn zero_cost_succeeds_even_when_empty() {
        let mut bucket = TokenBucket::new(3, 1, 0).expect("valid config");
        assert_eq!(bucket.try_acquire(3, 0), Ok(true));
        assert_eq!(bucket.try_acquire(0, 0), Ok(true));
        assert_eq!(bucket.available_tokens(0), Ok(0));
    }
}
