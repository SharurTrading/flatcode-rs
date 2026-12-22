//! Schedule retries only while both a retry budget and a backoff allow them.

use crate::deadline_backoff::DeadlineBackoff;
use crate::retry_budget::{RetryBudget, RetryDecision};

/// Combines a [`RetryBudget`] with a [`DeadlineBackoff`] into one decision.
///
/// A retry is scheduled only when the backoff produces a tick and the
/// budget reserves that retry. Budget is consumed only for a tick that is
/// actually returned, and the backoff advances only then too. A backward
/// or overflowing clock yields `None` with no budget or backoff change.
#[derive(Debug)]
pub struct BudgetedRetryScheduler {
    budget: RetryBudget,
    backoff: DeadlineBackoff,
}

impl BudgetedRetryScheduler {
    /// Creates a scheduler from an already configured budget and backoff.
    #[must_use]
    pub const fn new(budget: RetryBudget, backoff: DeadlineBackoff) -> Self {
        Self { budget, backoff }
    }

    /// Returns the next attempt tick after a failure, or `None` to stop.
    ///
    /// `None` means the backoff passed its deadline, the budget had no
    /// reservation for the proposed retry, or the tick was invalid. No
    /// budget is consumed unless a tick is returned.
    pub fn next_attempt_tick(&mut self, failed_at_tick: u64) -> Option<u64> {
        // Probe on a copy so a refused reservation leaves the backoff intact.
        let mut probe = self.backoff;
        let candidate_tick = probe.next_attempt_tick(failed_at_tick)?;
        let delay_ticks = candidate_tick.saturating_sub(failed_at_tick);
        match self.budget.reserve_retry(failed_at_tick, delay_ticks) {
            Ok(RetryDecision::Allowed) => {
                self.backoff = probe;
                Some(candidate_tick)
            }
            Ok(RetryDecision::Exhausted | RetryDecision::DeadlineExceeded) | Err(_) => None,
        }
    }

    /// Returns how many retry reservations remain unused.
    #[must_use]
    pub fn remaining_retries(&self) -> u32 {
        self.budget.remaining_retries()
    }

    /// Returns how many attempts have been scheduled so far.
    #[must_use]
    pub fn attempts_made(&self) -> u64 {
        self.backoff.attempts_made()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scheduler(max_retries: u32, max_elapsed: u64, deadline: u64) -> BudgetedRetryScheduler {
        BudgetedRetryScheduler::new(
            RetryBudget::new(max_retries, max_elapsed, 0),
            DeadlineBackoff::new(10, 1_000, deadline).expect("valid backoff"),
        )
    }

    #[test]
    fn schedules_backoff_ticks_and_consumes_budget_per_retry() {
        let mut sched = scheduler(3, 10_000, 10_000);

        assert_eq!(sched.next_attempt_tick(0), Some(10));
        assert_eq!(sched.remaining_retries(), 2);
        assert_eq!(sched.next_attempt_tick(10), Some(30));
        assert_eq!(sched.next_attempt_tick(30), Some(70));
        assert_eq!(sched.remaining_retries(), 0);
        assert_eq!(sched.attempts_made(), 3);
    }

    #[test]
    fn exhausted_budget_stops_without_advancing_backoff() {
        let mut sched = scheduler(1, 10_000, 10_000);
        assert_eq!(sched.next_attempt_tick(0), Some(10));

        assert_eq!(sched.next_attempt_tick(10), None);

        assert_eq!(sched.remaining_retries(), 0);
        assert_eq!(sched.attempts_made(), 1);
    }

    #[test]
    fn backoff_past_deadline_consumes_no_budget() {
        let mut sched = scheduler(3, 10_000, 15);

        assert_eq!(sched.next_attempt_tick(10), None);

        assert_eq!(sched.remaining_retries(), 3);
        assert_eq!(sched.attempts_made(), 0);
        // The refused probe changed nothing, so an in-deadline failure works.
        assert_eq!(sched.next_attempt_tick(5), Some(15));
        assert_eq!(sched.remaining_retries(), 2);
        assert_eq!(sched.attempts_made(), 1);
    }

    #[test]
    fn budget_elapsed_limit_refuses_without_spending_or_advancing() {
        // The backoff wants +10 from tick 95, but only 5 ticks of budget remain.
        let mut sched = scheduler(3, 100, 10_000);

        assert_eq!(sched.next_attempt_tick(95), None);

        assert_eq!(sched.remaining_retries(), 3);
        assert_eq!(sched.attempts_made(), 0);
    }

    #[test]
    fn attempt_exactly_at_both_limits_is_scheduled() {
        let mut sched = BudgetedRetryScheduler::new(
            RetryBudget::new(1, 100, 0),
            DeadlineBackoff::new(10, 10, 100).expect("valid backoff"),
        );

        assert_eq!(sched.next_attempt_tick(90), Some(100));
        assert_eq!(sched.remaining_retries(), 0);
        assert_eq!(sched.next_attempt_tick(100), None);
    }

    #[test]
    fn backward_clock_returns_none_and_changes_nothing() {
        let mut sched = scheduler(3, 10_000, 10_000);
        assert_eq!(sched.next_attempt_tick(50), Some(60));

        assert_eq!(sched.next_attempt_tick(40), None);

        assert_eq!(sched.remaining_retries(), 2);
        assert_eq!(sched.attempts_made(), 1);
        assert_eq!(sched.next_attempt_tick(60), Some(80));
        assert_eq!(sched.remaining_retries(), 1);
    }

    #[test]
    fn zero_retry_budget_never_schedules() {
        let mut sched = scheduler(0, 10_000, 10_000);

        assert_eq!(sched.next_attempt_tick(0), None);
        assert_eq!(sched.attempts_made(), 0);
        assert_eq!(sched.remaining_retries(), 0);
    }
}
