//! Sliding-window rate limiting over caller-supplied ticks.

use std::collections::VecDeque;
use std::fmt;

/// Invalid sliding-window configuration.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SlidingWindowConfigError {
    /// The event limit must be positive.
    ZeroLimit,
    /// The window must be positive.
    ZeroWindow,
}

impl fmt::Display for SlidingWindowConfigError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ZeroLimit => formatter.write_str("sliding window limit must be positive"),
            Self::ZeroWindow => formatter.write_str("sliding window must be positive"),
        }
    }
}

impl std::error::Error for SlidingWindowConfigError {}

/// The supplied tick precedes the last observed tick.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClockMovedBackward {
    /// Last tick the limiter observed.
    pub last_tick: u64,
    /// Tick supplied by the caller.
    pub now_tick: u64,
}

impl fmt::Display for ClockMovedBackward {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("sliding window clock moved backward")
    }
}

impl std::error::Error for ClockMovedBackward {}

/// Admits at most `limit` events in any trailing `window_ticks` window.
///
/// Accepted ticks are stored in arrival order, so memory stays bounded by
/// the limit. An event exactly `window_ticks` old no longer counts.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SlidingWindowLimiter {
    limit: usize,
    window_ticks: u64,
    event_ticks: VecDeque<u64>,
    last_tick: Option<u64>,
}

impl SlidingWindowLimiter {
    /// Creates an empty limiter.
    ///
    /// # Errors
    /// Returns an error if the limit or window is zero.
    pub fn new(limit: usize, window_ticks: u64) -> Result<Self, SlidingWindowConfigError> {
        if limit == 0 {
            return Err(SlidingWindowConfigError::ZeroLimit);
        }
        if window_ticks == 0 {
            return Err(SlidingWindowConfigError::ZeroWindow);
        }
        Ok(Self {
            limit,
            window_ticks,
            event_ticks: VecDeque::new(),
            last_tick: None,
        })
    }

    /// Records an event at `now_tick` if the window has room.
    ///
    /// # Errors
    /// Returns an error without changing state if the clock moved backward.
    pub fn try_acquire(&mut self, now_tick: u64) -> Result<bool, ClockMovedBackward> {
        self.evict(now_tick)?;
        if self.event_ticks.len() >= self.limit {
            return Ok(false);
        }
        self.event_ticks.push_back(now_tick);
        Ok(true)
    }

    /// Evicts expired events and returns the count in the current window.
    ///
    /// # Errors
    /// Returns an error without changing state if the clock moved backward.
    pub fn current_count(&mut self, now_tick: u64) -> Result<usize, ClockMovedBackward> {
        self.evict(now_tick)?;
        Ok(self.event_ticks.len())
    }

    /// Returns the configured event limit.
    #[must_use]
    pub const fn limit(&self) -> usize {
        self.limit
    }

    fn evict(&mut self, now_tick: u64) -> Result<(), ClockMovedBackward> {
        if let Some(last_tick) = self.last_tick
            && now_tick < last_tick
        {
            return Err(ClockMovedBackward {
                last_tick,
                now_tick,
            });
        }
        self.last_tick = Some(now_tick);
        // No cutoff exists before one full window has elapsed since tick 0.
        if let Some(cutoff_tick) = now_tick.checked_sub(self.window_ticks) {
            while self
                .event_ticks
                .front()
                .is_some_and(|tick| *tick <= cutoff_tick)
            {
                self.event_ticks.pop_front();
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_zero_limit_or_window() {
        assert_eq!(
            SlidingWindowLimiter::new(0, 10),
            Err(SlidingWindowConfigError::ZeroLimit)
        );
        assert_eq!(
            SlidingWindowLimiter::new(2, 0),
            Err(SlidingWindowConfigError::ZeroWindow)
        );
    }

    #[test]
    fn admits_up_to_limit_then_denies() {
        let mut limiter = SlidingWindowLimiter::new(2, 10).expect("valid config");
        assert_eq!(limiter.try_acquire(1), Ok(true));
        assert_eq!(limiter.try_acquire(2), Ok(true));
        assert_eq!(limiter.try_acquire(3), Ok(false));
        assert_eq!(limiter.current_count(3), Ok(2));
    }

    #[test]
    fn event_exactly_window_old_no_longer_counts() {
        let mut limiter = SlidingWindowLimiter::new(1, 10).expect("valid config");
        assert_eq!(limiter.try_acquire(5), Ok(true));
        assert_eq!(limiter.try_acquire(14), Ok(false));
        assert_eq!(limiter.try_acquire(15), Ok(true));
        assert_eq!(limiter.current_count(15), Ok(1));
    }

    #[test]
    fn denied_event_is_not_recorded() {
        let mut limiter = SlidingWindowLimiter::new(1, 10).expect("valid config");
        assert_eq!(limiter.try_acquire(0), Ok(true));
        assert_eq!(limiter.try_acquire(9), Ok(false));
        // Only the tick-0 event exists, so tick 10 frees the slot.
        assert_eq!(limiter.try_acquire(10), Ok(true));
    }

    #[test]
    fn backward_clock_errors_without_changing_state() {
        let mut limiter = SlidingWindowLimiter::new(2, 10).expect("valid config");
        assert_eq!(limiter.try_acquire(5), Ok(true));
        assert_eq!(
            limiter.try_acquire(4),
            Err(ClockMovedBackward {
                last_tick: 5,
                now_tick: 4
            })
        );
        assert_eq!(limiter.current_count(5), Ok(1));
    }

    #[test]
    fn window_slides_gradually_not_in_blocks() {
        let mut limiter = SlidingWindowLimiter::new(2, 10).expect("valid config");
        assert_eq!(limiter.try_acquire(0), Ok(true));
        assert_eq!(limiter.try_acquire(9), Ok(true));
        assert_eq!(limiter.current_count(10), Ok(1));
        assert_eq!(limiter.try_acquire(10), Ok(true));
        assert_eq!(limiter.current_count(19), Ok(1));
    }
}
