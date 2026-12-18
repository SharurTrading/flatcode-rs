//! Reservation decisions for retries within count and elapsed-time limits.

use std::fmt;

/// A retry scheduling decision.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RetryDecision {
    /// A retry has been reserved and consumes one unit of the budget.
    Allowed,
    /// All available retry reservations have been consumed.
    Exhausted,
    /// The requested delay extends past the elapsed-time limit.
    DeadlineExceeded,
}

/// Invalid time input to a retry budget.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RetryBudgetError {
    /// The supplied time precedes the last observed time.
    ClockMovedBackward,
    /// The retry time cannot be represented as a timestamp.
    RetryTimeOverflow,
}

impl fmt::Display for RetryBudgetError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ClockMovedBackward => formatter.write_str("retry budget clock moved backward"),
            Self::RetryTimeOverflow => formatter.write_str("retry time is out of range"),
        }
    }
}

impl std::error::Error for RetryBudgetError {}

/// A budget for retry reservations following an initial attempt.
///
/// The caller supplies timestamps from one monotonic clock
/// and is responsible for executing reserved retries at the intended times.
#[derive(Debug)]
pub struct RetryBudget {
    remaining_retries: u32,
    max_elapsed_ticks: u64,
    started_at: u64,
    last_observed_tick: u64,
}

impl RetryBudget {
    /// Creates a budget at the start of the initial attempt.
    ///
    /// Zero retries disables retries. A zero time limit permits only
    /// zero-delay reservations at the starting time.
    #[must_use]
    pub fn new(max_retries: u32, max_elapsed_ticks: u64, started_at: u64) -> Self {
        Self {
            remaining_retries: max_retries,
            max_elapsed_ticks,
            started_at,
            last_observed_tick: started_at,
        }
    }

    /// Returns the number of unused retry reservations.
    #[must_use]
    pub fn remaining_retries(&self) -> u32 {
        self.remaining_retries
    }

    /// Reserves a retry if count and elapsed-time limits allow it.
    ///
    /// The delay may end exactly at the elapsed-time limit. Count exhaustion
    /// takes precedence over deadline exhaustion. A declined reservation does
    /// not consume count, but still advances the last observed time.
    ///
    /// # Errors
    ///
    /// Returns an error without changing state if time moves backward or the
    /// sum of the supplied timestamp and delay overflows.
    pub fn reserve_retry(
        &mut self,
        now_tick: u64,
        delay_ticks: u64,
    ) -> Result<RetryDecision, RetryBudgetError> {
        if now_tick < self.last_observed_tick {
            return Err(RetryBudgetError::ClockMovedBackward);
        }
        if now_tick.checked_add(delay_ticks).is_none() {
            return Err(RetryBudgetError::RetryTimeOverflow);
        }
        self.last_observed_tick = now_tick;
        if self.remaining_retries == 0 {
            return Ok(RetryDecision::Exhausted);
        }
        let elapsed_ticks = now_tick.saturating_sub(self.started_at);
        if elapsed_ticks > self.max_elapsed_ticks
            || delay_ticks > self.max_elapsed_ticks.saturating_sub(elapsed_ticks)
        {
            return Ok(RetryDecision::DeadlineExceeded);
        }
        self.remaining_retries = self.remaining_retries.saturating_sub(1);
        Ok(RetryDecision::Allowed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reserves_only_affordable_retries_and_preserves_budget_on_rejection() {
        let mut budget = RetryBudget::new(2, 100, 10);
        assert_eq!(
            budget.reserve_retry(9, 0),
            Err(RetryBudgetError::ClockMovedBackward)
        );
        assert_eq!(budget.remaining_retries(), 2);
        assert_eq!(
            budget.reserve_retry(20, 91),
            Ok(RetryDecision::DeadlineExceeded)
        );
        assert_eq!(budget.remaining_retries(), 2);
        assert_eq!(
            budget.reserve_retry(19, 0),
            Err(RetryBudgetError::ClockMovedBackward)
        );
        assert_eq!(budget.reserve_retry(20, 90), Ok(RetryDecision::Allowed));
        assert_eq!(budget.remaining_retries(), 1);
        assert_eq!(budget.reserve_retry(110, 0), Ok(RetryDecision::Allowed));
        assert_eq!(budget.remaining_retries(), 0);
        assert_eq!(budget.reserve_retry(111, 1), Ok(RetryDecision::Exhausted));
    }

    #[test]
    fn expired_budget_preserves_remaining_retry() {
        let mut expired = RetryBudget::new(1, 20, 10);
        assert_eq!(
            expired.reserve_retry(31, 0),
            Ok(RetryDecision::DeadlineExceeded)
        );
        assert_eq!(expired.remaining_retries(), 1);
    }

    #[test]
    fn overflow_does_not_spend_retry() {
        let mut at_limit = RetryBudget::new(1, 0, u64::MAX);
        assert_eq!(
            at_limit.reserve_retry(u64::MAX, 1),
            Err(RetryBudgetError::RetryTimeOverflow)
        );
        assert_eq!(at_limit.remaining_retries(), 1);
        assert_eq!(
            at_limit.reserve_retry(u64::MAX, 0),
            Ok(RetryDecision::Allowed)
        );
    }

    #[test]
    fn zero_retry_budget_is_exhausted() {
        let mut disabled = RetryBudget::new(0, 100, 0);
        assert_eq!(disabled.reserve_retry(0, 0), Ok(RetryDecision::Exhausted));
    }
}
