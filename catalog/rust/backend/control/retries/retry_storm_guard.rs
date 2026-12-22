//! A retry budget that throttles retry storms with a token bucket.

use crate::token_bucket::TokenBucket;

pub use crate::token_bucket::{TokenBucketConfigError, TokenBucketError};

/// Bounds how many retries may start, so failures cannot amplify load.
///
/// Each retry spends one token from a bucket that refills at a fixed
/// rate. When a dependency fails and every caller retries at once, the
/// bucket empties and further retries are refused until time refills
/// it, which caps the retry rate instead of letting it grow with the
/// failure rate. The bucket starts full, so an initial burst of
/// retries up to the capacity is allowed; size the capacity as that
/// burst allowance. Unlike per-success retry budgets, tokens here are
/// earned by elapsed time rather than by successful calls, so the
/// guard also recovers while the dependency is fully down — at the
/// refill rate the operator chose, not faster.
///
/// ```
/// use app_components::retry_storm_guard::RetryStormGuard;
/// let mut guard = RetryStormGuard::new(2, 1, 0)?;
/// assert_eq!(guard.allow_retry(0), Ok(true));
/// assert_eq!(guard.allow_retry(0), Ok(true));
/// assert_eq!(guard.allow_retry(0), Ok(false));
/// assert_eq!(guard.allow_retry(1), Ok(true));
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug)]
pub struct RetryStormGuard {
    bucket: TokenBucket,
}

impl RetryStormGuard {
    /// Creates a guard whose bucket starts full at `now_tick`.
    ///
    /// # Errors
    /// Returns the bucket configuration error when the capacity or the
    /// refill rate is zero.
    pub fn new(
        capacity_tokens: u64,
        refill_tokens_per_tick: u64,
        now_tick: u64,
    ) -> Result<Self, TokenBucketConfigError> {
        Ok(Self {
            bucket: TokenBucket::new(capacity_tokens, refill_tokens_per_tick, now_tick)?,
        })
    }

    /// Spends one token to allow a retry at `now_tick`.
    ///
    /// Returns `Ok(false)` and spends nothing when the bucket is empty.
    ///
    /// # Errors
    /// Returns an error without changing state if the clock moved
    /// backward.
    pub fn allow_retry(&mut self, now_tick: u64) -> Result<bool, TokenBucketError> {
        self.bucket.try_acquire(1, now_tick)
    }

    /// Returns how many retries could start at `now_tick`.
    ///
    /// # Errors
    /// Returns an error without changing state if the clock moved
    /// backward.
    pub fn available(&mut self, now_tick: u64) -> Result<u64, TokenBucketError> {
        self.bucket.available_tokens(now_tick)
    }

    /// Returns the retry burst capacity in tokens.
    #[must_use]
    pub const fn capacity_tokens(&self) -> u64 {
        self.bucket.capacity_tokens()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zero_capacity_or_refill_is_rejected() {
        assert_eq!(
            RetryStormGuard::new(0, 1, 0).err(),
            Some(TokenBucketConfigError::ZeroCapacity)
        );
        assert_eq!(
            RetryStormGuard::new(1, 0, 0).err(),
            Some(TokenBucketConfigError::ZeroRefill)
        );
    }

    #[test]
    fn initial_burst_is_the_full_capacity_then_refuses() -> Result<(), Box<dyn std::error::Error>> {
        let mut guard = RetryStormGuard::new(3, 1, 100)?;
        assert_eq!(guard.capacity_tokens(), 3);
        assert_eq!(guard.available(100), Ok(3));
        for _ in 0..3 {
            assert_eq!(guard.allow_retry(100), Ok(true));
        }
        assert_eq!(guard.allow_retry(100), Ok(false));
        assert_eq!(guard.available(100), Ok(0));
        Ok(())
    }

    #[test]
    fn retries_refill_with_elapsed_ticks_up_to_capacity() -> Result<(), Box<dyn std::error::Error>>
    {
        let mut guard = RetryStormGuard::new(2, 1, 0)?;
        assert_eq!(guard.allow_retry(0), Ok(true));
        assert_eq!(guard.allow_retry(0), Ok(true));
        assert_eq!(guard.allow_retry(0), Ok(false));
        assert_eq!(guard.allow_retry(1), Ok(true));
        assert_eq!(guard.available(1_000), Ok(2));
        Ok(())
    }

    #[test]
    fn refused_retries_spend_nothing() -> Result<(), Box<dyn std::error::Error>> {
        let mut guard = RetryStormGuard::new(1, 1, 0)?;
        assert_eq!(guard.allow_retry(0), Ok(true));
        assert_eq!(guard.allow_retry(0), Ok(false));
        assert_eq!(guard.allow_retry(0), Ok(false));
        // One tick refills exactly one token for exactly one retry.
        assert_eq!(guard.allow_retry(1), Ok(true));
        assert_eq!(guard.allow_retry(1), Ok(false));
        Ok(())
    }

    #[test]
    fn a_backward_clock_is_an_error_not_a_retry() -> Result<(), Box<dyn std::error::Error>> {
        let mut guard = RetryStormGuard::new(2, 1, 50)?;
        assert_eq!(
            guard.allow_retry(49),
            Err(TokenBucketError::ClockMovedBackward {
                last_tick: 50,
                now_tick: 49,
            })
        );
        assert_eq!(guard.available(50), Ok(2));
        Ok(())
    }

    #[test]
    fn a_storm_is_capped_at_the_refill_rate() -> Result<(), Box<dyn std::error::Error>> {
        let mut guard = RetryStormGuard::new(1, 2, 0)?;
        assert_eq!(guard.allow_retry(0), Ok(true));
        // Capacity 1 caps accrual: waiting cannot bank extra retries.
        assert_eq!(guard.available(10), Ok(1));
        assert_eq!(guard.allow_retry(10), Ok(true));
        assert_eq!(guard.allow_retry(10), Ok(false));
        Ok(())
    }
}
