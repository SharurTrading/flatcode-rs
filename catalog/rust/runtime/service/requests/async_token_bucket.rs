//! An asynchronous token bucket that waiters refill one interval at a time.

use std::{
    fmt,
    sync::{Arc, Mutex, PoisonError},
    time::Duration,
};

/// Why a token bucket configuration was rejected.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TokenBucketConfigError {
    /// The bucket capacity is zero, so no cost could ever be granted.
    ZeroCapacity,
    /// The refill grants zero tokens, so an empty bucket never recovers.
    NoRefillTokens,
    /// The refill interval is zero, so waiting would spin.
    ZeroRefillInterval,
}

impl fmt::Display for TokenBucketConfigError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::ZeroCapacity => "token bucket capacity must be positive",
            Self::NoRefillTokens => "token bucket refill must grant at least one token",
            Self::ZeroRefillInterval => "token bucket refill interval must be positive",
        })
    }
}

impl std::error::Error for TokenBucketConfigError {}

/// One request asked for more tokens than the bucket can ever hold.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CostExceedsCapacity {
    /// Tokens the request asked for.
    pub requested: u32,
    /// Bucket capacity in tokens.
    pub capacity: u32,
}

impl fmt::Display for CostExceedsCapacity {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "requested {} tokens from a bucket holding at most {}",
            self.requested, self.capacity
        )
    }
}

impl std::error::Error for CostExceedsCapacity {}

#[derive(Debug)]
struct State {
    available: u32,
    refilling: bool,
}

struct RefillGuard<'a>(&'a AsyncTokenBucket);

impl Drop for RefillGuard<'_> {
    fn drop(&mut self) {
        self.0.lock_state().refilling = false;
    }
}

/// A cloneable token bucket whose waiters sleep between refills.
///
/// The bucket starts full. Refills are waiter-driven rather than
/// clock-driven: when a request cannot be granted, one waiter takes the
/// refiller role, sleeps one refill interval, and adds the refill amount
/// capped at capacity. Other waiters sleep the same interval and re-check
/// without adding, so concurrent waiters cannot over-refill the bucket.
/// Fairness is approximate only: after a refill, whichever waiter locks
/// the state first is granted first, in mutex acquisition order. A
/// request whose cost needs several refills waits several intervals.
#[derive(Debug, Clone)]
pub struct AsyncTokenBucket {
    capacity: u32,
    refill_tokens: u32,
    refill_interval: Duration,
    state: Arc<Mutex<State>>,
}

impl AsyncTokenBucket {
    /// Creates a bucket that starts full at `capacity` tokens.
    ///
    /// # Errors
    /// Returns [`TokenBucketConfigError`] when the capacity, the refill
    /// amount, or the refill interval is zero.
    pub fn new(
        capacity: u32,
        refill_tokens: u32,
        refill_interval: Duration,
    ) -> Result<Self, TokenBucketConfigError> {
        if capacity == 0 {
            return Err(TokenBucketConfigError::ZeroCapacity);
        }
        if refill_tokens == 0 {
            return Err(TokenBucketConfigError::NoRefillTokens);
        }
        if refill_interval.is_zero() {
            return Err(TokenBucketConfigError::ZeroRefillInterval);
        }
        Ok(Self {
            capacity,
            refill_tokens,
            refill_interval,
            state: Arc::new(Mutex::new(State {
                available: capacity,
                refilling: false,
            })),
        })
    }

    /// Waits until `tokens` can be deducted, refilling as needed.
    ///
    /// # Errors
    /// Returns [`CostExceedsCapacity`] immediately, without waiting, when
    /// `tokens` exceeds the bucket capacity. Requesting zero tokens
    /// always succeeds at once.
    pub async fn acquire(&self, tokens: u32) -> Result<(), CostExceedsCapacity> {
        if tokens > self.capacity {
            return Err(CostExceedsCapacity {
                requested: tokens,
                capacity: self.capacity,
            });
        }
        loop {
            enum Step {
                Granted,
                Refill,
                Wait,
            }
            let step = {
                let mut state = self.lock_state();
                if state.available >= tokens {
                    state.available = state.available.saturating_sub(tokens);
                    Step::Granted
                } else if state.refilling {
                    Step::Wait
                } else {
                    state.refilling = true;
                    Step::Refill
                }
            };
            match step {
                Step::Granted => return Ok(()),
                Step::Refill => {
                    // Cancellation while sleeping must let another waiter take over.
                    let _refill = RefillGuard(self);
                    tokio::time::sleep(self.refill_interval).await;
                    let mut state = self.lock_state();
                    state.available = state
                        .available
                        .saturating_add(self.refill_tokens)
                        .min(self.capacity);
                }
                Step::Wait => {
                    tokio::time::sleep(self.refill_interval).await;
                }
            }
        }
    }

    /// Deducts `tokens` without waiting, returning whether it could.
    ///
    /// A cost above capacity, or above what is currently available,
    /// returns `false` and changes nothing.
    #[must_use]
    pub fn try_acquire(&self, tokens: u32) -> bool {
        if tokens > self.capacity {
            return false;
        }
        let mut state = self.lock_state();
        if state.available < tokens {
            return false;
        }
        state.available = state.available.saturating_sub(tokens);
        true
    }

    /// Returns the tokens available right now, without refilling.
    #[must_use]
    pub fn available(&self) -> u32 {
        self.lock_state().available
    }

    /// Returns the bucket capacity in tokens.
    #[must_use]
    pub const fn capacity(&self) -> u32 {
        self.capacity
    }

    fn lock_state(&self) -> std::sync::MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bucket(capacity: u32, refill_tokens: u32) -> AsyncTokenBucket {
        AsyncTokenBucket::new(capacity, refill_tokens, Duration::from_millis(5))
            .expect("valid bucket configuration")
    }

    #[tokio::test(flavor = "current_thread")]
    async fn cancelling_the_refiller_allows_the_next_waiter_to_refill() {
        let bucket = bucket(1, 1);
        assert!(bucket.try_acquire(1));
        tokio::select! {
            biased;
            _ = bucket.acquire(1) => panic!("empty bucket granted a token"),
            () = std::future::ready(()) => {}
        }
        assert!(!bucket.lock_state().refilling);
        let retry = tokio::time::timeout(Duration::from_secs(1), bucket.acquire(1)).await;
        assert_eq!(retry.expect("refill must make progress"), Ok(()));
    }

    #[test]
    fn new_rejects_zero_capacity() {
        assert_eq!(
            AsyncTokenBucket::new(0, 1, Duration::from_millis(5)).expect_err("zero capacity"),
            TokenBucketConfigError::ZeroCapacity
        );
    }

    #[test]
    fn new_rejects_zero_refill_tokens() {
        assert_eq!(
            AsyncTokenBucket::new(4, 0, Duration::from_millis(5)).expect_err("zero refill"),
            TokenBucketConfigError::NoRefillTokens
        );
    }

    #[test]
    fn new_rejects_zero_refill_interval() {
        assert_eq!(
            AsyncTokenBucket::new(4, 1, Duration::ZERO).expect_err("zero interval"),
            TokenBucketConfigError::ZeroRefillInterval
        );
    }

    #[test]
    fn bucket_starts_full_then_try_acquire_fails_when_drained() {
        let bucket = bucket(3, 1);
        assert_eq!(bucket.available(), 3);
        assert_eq!(bucket.capacity(), 3);
        assert!(bucket.try_acquire(2));
        assert!(bucket.try_acquire(1));
        assert_eq!(bucket.available(), 0);
        assert!(!bucket.try_acquire(1));
        assert!(bucket.try_acquire(0));
    }

    #[tokio::test(flavor = "current_thread")]
    async fn cost_above_capacity_fails_immediately_for_both_acquire_forms() {
        let bucket = bucket(2, 1);
        assert_eq!(
            bucket.acquire(3).await.expect_err("cost above capacity"),
            CostExceedsCapacity {
                requested: 3,
                capacity: 2
            }
        );
        assert!(!bucket.try_acquire(3));
        assert_eq!(bucket.available(), 2);
    }

    #[tokio::test(flavor = "current_thread")]
    async fn acquire_waits_for_a_refill_after_the_bucket_drains() {
        let bucket = bucket(2, 1);
        bucket.acquire(2).await.expect("burst up to capacity");
        assert!(!bucket.try_acquire(1));
        bucket.acquire(1).await.expect("one refill interval grants");
        assert_eq!(bucket.available(), 0);
    }

    #[tokio::test(flavor = "current_thread")]
    async fn refill_is_capped_at_capacity() {
        let bucket = bucket(2, 10);
        bucket.acquire(2).await.expect("burst up to capacity");
        bucket.acquire(1).await.expect("refill grants");
        // A refill of 10 capped at capacity 2 leaves 1, not 9.
        assert_eq!(bucket.available(), 1);
    }

    #[test]
    fn clones_share_one_bucket() {
        let bucket = bucket(2, 1);
        let clone = bucket.clone();
        assert!(clone.try_acquire(2));
        assert_eq!(bucket.available(), 0);
        assert!(!bucket.try_acquire(1));
    }
}
