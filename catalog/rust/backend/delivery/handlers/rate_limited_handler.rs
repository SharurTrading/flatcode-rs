//! Run a handler only when a token bucket can pay for the attempt.

use crate::token_bucket::{TokenBucket, TokenBucketConfigError, TokenBucketError};
use std::fmt;

/// The outcome of an admitted or rate-limited handling attempt.
#[derive(Debug, PartialEq, Eq)]
pub enum HandleOutcome<R> {
    /// Tokens were acquired and the handler produced this value.
    Handled(R),
    /// Tokens were insufficient, so the handler never ran.
    RateLimited,
}

/// Why a handling attempt failed.
#[derive(Debug, PartialEq, Eq)]
pub enum HandleError<E> {
    /// The token bucket rejected the acquisition itself.
    Bucket(TokenBucketError),
    /// Tokens were acquired and the handler returned this error.
    Handler(E),
}

impl<E: fmt::Display> fmt::Display for HandleError<E> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Bucket(error) => write!(formatter, "rate limit check failed: {error}"),
            Self::Handler(error) => write!(formatter, "handler failed: {error}"),
        }
    }
}

impl<E: fmt::Debug + fmt::Display> std::error::Error for HandleError<E> {}

/// Gates handler execution behind one [`TokenBucket`].
///
/// The token cost pays for the attempt: when an admitted handler fails, its
/// tokens are not refunded. A rate-limited attempt runs no handler code and
/// spends nothing.
#[derive(Debug)]
pub struct RateLimitedHandler {
    bucket: TokenBucket,
}

impl RateLimitedHandler {
    /// Creates a handler gate over a fresh, full token bucket.
    ///
    /// # Errors
    /// Returns the bucket configuration error if capacity or refill rate
    /// is zero.
    pub fn new(
        capacity_tokens: u64,
        refill_tokens_per_tick: u64,
        now_tick: u64,
    ) -> Result<Self, TokenBucketConfigError> {
        Ok(Self {
            bucket: TokenBucket::new(capacity_tokens, refill_tokens_per_tick, now_tick)?,
        })
    }

    /// Pays `cost_tokens`, then runs `handler` only if payment succeeded.
    ///
    /// # Errors
    /// Returns [`HandleError::Bucket`] without running the handler when the
    /// bucket rejects the acquisition, and [`HandleError::Handler`] when an
    /// admitted handler fails. Handler failures do not refund tokens.
    pub fn handle<R, E>(
        &mut self,
        cost_tokens: u64,
        now_tick: u64,
        handler: impl FnOnce() -> Result<R, E>,
    ) -> Result<HandleOutcome<R>, HandleError<E>> {
        match self.bucket.try_acquire(cost_tokens, now_tick) {
            Err(error) => Err(HandleError::Bucket(error)),
            Ok(false) => Ok(HandleOutcome::RateLimited),
            Ok(true) => handler()
                .map(HandleOutcome::Handled)
                .map_err(HandleError::Handler),
        }
    }

    /// Refills up to `now_tick` and reports the available tokens.
    ///
    /// # Errors
    /// Returns the bucket error without changing state if the clock moved
    /// backward.
    pub fn available_tokens(&mut self, now_tick: u64) -> Result<u64, TokenBucketError> {
        self.bucket.available_tokens(now_tick)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    #[test]
    fn rejects_invalid_bucket_configuration() {
        assert!(matches!(
            RateLimitedHandler::new(0, 1, 0),
            Err(TokenBucketConfigError::ZeroCapacity)
        ));
        assert!(matches!(
            RateLimitedHandler::new(10, 0, 0),
            Err(TokenBucketConfigError::ZeroRefill)
        ));
    }

    #[test]
    fn admitted_handler_runs_and_spends_tokens() {
        let mut gate = RateLimitedHandler::new(10, 1, 0).expect("valid config");
        let outcome = gate
            .handle(4, 0, || Ok::<u32, &'static str>(7))
            .expect("admitted");

        assert_eq!(outcome, HandleOutcome::Handled(7));
        assert_eq!(gate.available_tokens(0), Ok(6));
    }

    #[test]
    fn rate_limited_attempt_never_runs_handler_or_spends() {
        let mut gate = RateLimitedHandler::new(3, 1, 0).expect("valid config");
        let drained = gate
            .handle(3, 0, || Ok::<u32, &'static str>(1))
            .expect("first attempt admitted");
        assert_eq!(drained, HandleOutcome::Handled(1));

        let ran = Cell::new(false);
        let outcome = gate
            .handle(1, 0, || {
                ran.set(true);
                Ok::<u32, &'static str>(2)
            })
            .expect("rate limited without error");

        assert_eq!(outcome, HandleOutcome::RateLimited);
        assert!(!ran.get());
        assert_eq!(gate.available_tokens(0), Ok(0));
    }

    #[test]
    fn handler_error_does_not_refund_tokens() {
        let mut gate = RateLimitedHandler::new(10, 1, 0).expect("valid config");
        let failure = gate
            .handle(6, 0, || Err::<u32, &'static str>("boom"))
            .expect_err("handler fails");

        assert_eq!(failure, HandleError::Handler("boom"));
        assert_eq!(gate.available_tokens(0), Ok(4));
    }

    #[test]
    fn bucket_error_skips_handler_and_preserves_tokens() {
        let mut gate = RateLimitedHandler::new(10, 1, 5).expect("valid config");
        let ran = Cell::new(false);
        let failure = gate
            .handle(1, 4, || {
                ran.set(true);
                Ok::<u32, &'static str>(1)
            })
            .expect_err("clock moved backward");

        assert_eq!(
            failure,
            HandleError::Bucket(TokenBucketError::ClockMovedBackward {
                last_tick: 5,
                now_tick: 4,
            })
        );
        assert!(!ran.get());
        assert_eq!(gate.available_tokens(5), Ok(10));

        let too_costly = gate
            .handle(11, 5, || Ok::<u32, &'static str>(1))
            .expect_err("cost exceeds capacity");
        assert_eq!(
            too_costly,
            HandleError::Bucket(TokenBucketError::CostExceedsCapacity {
                cost_tokens: 11,
                capacity_tokens: 10,
            })
        );
        assert_eq!(gate.available_tokens(5), Ok(10));
    }

    #[test]
    fn refilled_tokens_admit_a_later_attempt() {
        let mut gate = RateLimitedHandler::new(2, 1, 0).expect("valid config");
        let first = gate
            .handle(2, 0, || Ok::<u32, &'static str>(1))
            .expect("admitted");
        assert_eq!(first, HandleOutcome::Handled(1));
        let limited = gate
            .handle(1, 0, || Ok::<u32, &'static str>(2))
            .expect("empty bucket limits");
        assert_eq!(limited, HandleOutcome::RateLimited);

        let refilled = gate
            .handle(1, 1, || Ok::<u32, &'static str>(3))
            .expect("refill admits");
        assert_eq!(refilled, HandleOutcome::Handled(3));
        assert!(HandleError::Handler("x").to_string().contains("handler"));
    }
}
