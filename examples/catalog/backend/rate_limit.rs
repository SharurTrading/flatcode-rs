//! Deterministic admission decisions for a single fixed-window rate limit.

use std::fmt;

/// Result of an admission request.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RateLimitDecision {
    /// The request consumes one admission in the current window.
    Allowed {
        /// Admissions remaining in this window.
        remaining: u32,
    },
    /// The current window has no remaining admissions.
    Limited {
        /// Milliseconds until the next window starts.
        retry_after_ms: u64,
    },
}

/// Invalid rate-limit configuration or time input.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RateLimitError {
    /// The maximum number of requests per window must be positive.
    ZeroLimit,
    /// The window duration must be positive.
    ZeroWindow,
    /// The supplied time precedes the last observed time.
    ClockMovedBackward,
}

impl fmt::Display for RateLimitError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ZeroLimit => formatter.write_str("rate limit must be positive"),
            Self::ZeroWindow => formatter.write_str("window duration must be positive"),
            Self::ClockMovedBackward => formatter.write_str("rate limit clock moved backward"),
        }
    }
}

impl std::error::Error for RateLimitError {}

/// An in-memory limiter with discrete windows anchored at construction time.
///
/// The caller supplies nondecreasing timestamps from one millisecond timeline.
/// Windows are independent, so admissions can occur on either side of a
/// window boundary in quick succession.
#[derive(Debug)]
pub struct FixedWindowRateLimiter {
    max_requests: u32,
    window_ms: u64,
    window_start_ms: u64,
    last_observed_ms: u64,
    remaining: u32,
}

impl FixedWindowRateLimiter {
    /// Creates a limiter whose first window starts at `now_ms`.
    ///
    /// # Errors
    ///
    /// Returns an error if either limit or duration is zero.
    pub fn new(max_requests: u32, window_ms: u64, now_ms: u64) -> Result<Self, RateLimitError> {
        if max_requests == 0 {
            return Err(RateLimitError::ZeroLimit);
        }
        if window_ms == 0 {
            return Err(RateLimitError::ZeroWindow);
        }
        Ok(Self {
            max_requests,
            window_ms,
            window_start_ms: now_ms,
            last_observed_ms: now_ms,
            remaining: max_requests,
        })
    }

    /// Attempts to consume a single admission at the supplied time.
    ///
    /// At an exact window boundary a fresh quota becomes available. A denied
    /// request does not consume additional quota. The retry delay is relative
    /// to the supplied time, even when the next boundary exceeds `u64::MAX`.
    ///
    /// # Errors
    ///
    /// Returns an error without changing state if time moves backward.
    pub fn try_acquire(&mut self, now_ms: u64) -> Result<RateLimitDecision, RateLimitError> {
        if now_ms < self.last_observed_ms {
            return Err(RateLimitError::ClockMovedBackward);
        }
        self.last_observed_ms = now_ms;
        let elapsed_ms = now_ms.saturating_sub(self.window_start_ms);
        let offset_ms = elapsed_ms.rem_euclid(self.window_ms);
        if elapsed_ms >= self.window_ms {
            self.window_start_ms = now_ms.saturating_sub(offset_ms);
            self.remaining = self.max_requests;
        }
        if self.remaining == 0 {
            return Ok(RateLimitDecision::Limited {
                retry_after_ms: self.window_ms.saturating_sub(offset_ms),
            });
        }
        self.remaining = self.remaining.saturating_sub(1);
        Ok(RateLimitDecision::Allowed {
            remaining: self.remaining,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn contract() {
        assert!(matches!(
            FixedWindowRateLimiter::new(0, 10, 0),
            Err(RateLimitError::ZeroLimit)
        ));
        assert!(matches!(
            FixedWindowRateLimiter::new(2, 0, 0),
            Err(RateLimitError::ZeroWindow)
        ));

        let mut limiter = FixedWindowRateLimiter::new(2, 10, 3).unwrap();
        assert_eq!(
            limiter.try_acquire(2),
            Err(RateLimitError::ClockMovedBackward)
        );
        assert_eq!(
            limiter.try_acquire(3),
            Ok(RateLimitDecision::Allowed { remaining: 1 })
        );
        assert_eq!(
            limiter.try_acquire(3),
            Ok(RateLimitDecision::Allowed { remaining: 0 })
        );
        assert_eq!(
            limiter.try_acquire(3),
            Ok(RateLimitDecision::Limited { retry_after_ms: 10 })
        );
        assert_eq!(
            limiter.try_acquire(12),
            Ok(RateLimitDecision::Limited { retry_after_ms: 1 })
        );
        assert_eq!(
            limiter.try_acquire(11),
            Err(RateLimitError::ClockMovedBackward)
        );
        assert_eq!(
            limiter.try_acquire(13),
            Ok(RateLimitDecision::Allowed { remaining: 1 })
        );
        assert_eq!(
            limiter.try_acquire(37),
            Ok(RateLimitDecision::Allowed { remaining: 1 })
        );
        assert_eq!(
            limiter.try_acquire(37),
            Ok(RateLimitDecision::Allowed { remaining: 0 })
        );
        assert_eq!(
            limiter.try_acquire(37),
            Ok(RateLimitDecision::Limited { retry_after_ms: 6 })
        );

        let mut extreme = FixedWindowRateLimiter::new(1, u64::MAX, u64::MAX).unwrap();
        assert_eq!(
            extreme.try_acquire(u64::MAX),
            Ok(RateLimitDecision::Allowed { remaining: 0 })
        );
        assert_eq!(
            extreme.try_acquire(u64::MAX),
            Ok(RateLimitDecision::Limited {
                retry_after_ms: u64::MAX
            })
        );
    }
}
