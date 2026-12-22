//! Exponential backoff that stops scheduling past a deadline tick.

use std::fmt;

/// Invalid deadline backoff configuration.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeadlineBackoffConfigError {
    /// The first delay must be positive.
    ZeroFirstDelay,
    /// The maximum delay must be at least the first delay.
    MaximumBelowFirst,
}

impl fmt::Display for DeadlineBackoffConfigError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ZeroFirstDelay => formatter.write_str("first delay must be positive"),
            Self::MaximumBelowFirst => formatter.write_str("maximum delay is below first delay"),
        }
    }
}

impl std::error::Error for DeadlineBackoffConfigError {}

/// Schedules retry ticks by doubling a delay until a deadline would pass.
///
/// Deterministic and jitter-free: the same failure ticks always produce
/// the same schedule. A tick exactly at the deadline is still scheduled.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DeadlineBackoff {
    next_delay_ticks: u64,
    max_delay_ticks: u64,
    deadline_tick: u64,
    attempts_made: u64,
}

impl DeadlineBackoff {
    /// Creates a schedule starting at `first_delay_ticks`.
    ///
    /// # Errors
    /// Returns an error if the first delay is zero or the maximum delay
    /// is below the first delay.
    pub fn new(
        first_delay_ticks: u64,
        max_delay_ticks: u64,
        deadline_tick: u64,
    ) -> Result<Self, DeadlineBackoffConfigError> {
        if first_delay_ticks == 0 {
            return Err(DeadlineBackoffConfigError::ZeroFirstDelay);
        }
        if max_delay_ticks < first_delay_ticks {
            return Err(DeadlineBackoffConfigError::MaximumBelowFirst);
        }
        Ok(Self {
            next_delay_ticks: first_delay_ticks,
            max_delay_ticks,
            deadline_tick,
            attempts_made: 0,
        })
    }

    /// Returns the next attempt tick after a failure, or `None` past the deadline.
    ///
    /// Each scheduled attempt doubles the delay for the following call,
    /// capped at the maximum. A `None` result changes no state.
    pub fn next_attempt_tick(&mut self, failed_at_tick: u64) -> Option<u64> {
        let candidate_tick = failed_at_tick.checked_add(self.next_delay_ticks)?;
        if candidate_tick > self.deadline_tick {
            return None;
        }
        self.attempts_made = self.attempts_made.saturating_add(1);
        self.next_delay_ticks = self
            .next_delay_ticks
            .saturating_mul(2)
            .min(self.max_delay_ticks);
        Some(candidate_tick)
    }

    /// Returns how many attempts have been scheduled so far.
    #[must_use]
    pub const fn attempts_made(&self) -> u64 {
        self.attempts_made
    }

    /// Returns the configured deadline tick.
    #[must_use]
    pub const fn deadline_tick(&self) -> u64 {
        self.deadline_tick
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_zero_first_delay_and_max_below_first() {
        assert_eq!(
            DeadlineBackoff::new(0, 10, 100),
            Err(DeadlineBackoffConfigError::ZeroFirstDelay)
        );
        assert_eq!(
            DeadlineBackoff::new(10, 9, 100),
            Err(DeadlineBackoffConfigError::MaximumBelowFirst)
        );
    }

    #[test]
    fn doubles_delay_between_attempts() {
        let mut backoff = DeadlineBackoff::new(10, 1_000, 10_000).expect("valid config");
        assert_eq!(backoff.next_attempt_tick(0), Some(10));
        assert_eq!(backoff.next_attempt_tick(10), Some(30));
        assert_eq!(backoff.next_attempt_tick(30), Some(70));
        assert_eq!(backoff.attempts_made(), 3);
    }

    #[test]
    fn delay_is_capped_at_maximum() {
        let mut backoff = DeadlineBackoff::new(10, 25, 10_000).expect("valid config");
        assert_eq!(backoff.next_attempt_tick(0), Some(10));
        assert_eq!(backoff.next_attempt_tick(10), Some(30));
        assert_eq!(backoff.next_attempt_tick(30), Some(55));
        assert_eq!(backoff.next_attempt_tick(55), Some(80));
    }

    #[test]
    fn attempt_exactly_at_deadline_is_scheduled_then_stops() {
        let mut backoff = DeadlineBackoff::new(10, 10, 20).expect("valid config");
        assert_eq!(backoff.next_attempt_tick(10), Some(20));
        assert_eq!(backoff.next_attempt_tick(20), None);
        assert_eq!(backoff.attempts_made(), 1);
    }

    #[test]
    fn none_result_changes_no_state() {
        let mut backoff = DeadlineBackoff::new(10, 10, 15).expect("valid config");
        assert_eq!(backoff.next_attempt_tick(10), None);
        assert_eq!(backoff.attempts_made(), 0);
        assert_eq!(backoff.next_attempt_tick(5), Some(15));
    }

    #[test]
    fn overflowing_candidate_returns_none() {
        let mut backoff = DeadlineBackoff::new(10, 10, u64::MAX).expect("valid config");
        assert_eq!(backoff.next_attempt_tick(u64::MAX - 5), None);
        assert_eq!(backoff.attempts_made(), 0);
    }
}
