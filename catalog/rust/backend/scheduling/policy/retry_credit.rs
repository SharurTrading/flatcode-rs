//! Shared retry credit that replenishes only with caller-reported successes.

use std::num::NonZeroU64;

/// A bounded credit budget for retry admission.
///
/// Initial and replenishment credit use the same units as per-retry cost.
/// The caller selects their ratio and reports actual successful outcomes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RetryCredit {
    available: u64,
    maximum: NonZeroU64,
    per_success: NonZeroU64,
    retry_cost: NonZeroU64,
}

impl RetryCredit {
    /// Creates a credit pool with an explicit starting balance.
    ///
    /// # Errors
    /// Returns an error if starting credit exceeds capacity or a single retry
    /// costs more than the maximum.
    pub fn new(
        maximum: NonZeroU64,
        initial: u64,
        per_success: NonZeroU64,
        retry_cost: NonZeroU64,
    ) -> Result<Self, InvalidCredit> {
        if initial > maximum.get() || retry_cost > maximum {
            return Err(InvalidCredit);
        }
        Ok(Self {
            available: initial,
            maximum,
            per_success,
            retry_cost,
        })
    }

    /// Adds credit for a successful operation, capped at capacity.
    pub fn record_success(&mut self) {
        self.available = self
            .available
            .saturating_add(self.per_success.get())
            .min(self.maximum.get());
    }

    /// Consumes one retry cost if available.
    pub fn reserve_retry(&mut self) -> bool {
        let Some(remaining) = self.available.checked_sub(self.retry_cost.get()) else {
            return false;
        };
        self.available = remaining;
        true
    }

    /// Returns the remaining credit.
    #[must_use]
    pub fn available(&self) -> u64 {
        self.available
    }
}

/// Credits or retry cost exceed configured capacity.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InvalidCredit;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_invalid_credit_configuration() {
        let credit = |n| NonZeroU64::new(n).expect("nonzero test input");
        assert_eq!(
            RetryCredit::new(credit(5), 6, credit(1), credit(2)),
            Err(InvalidCredit)
        );
        assert_eq!(
            RetryCredit::new(credit(5), 0, credit(1), credit(6)),
            Err(InvalidCredit)
        );
    }

    #[test]
    fn successful_work_earns_retry_credit_up_to_capacity() {
        let credit = |n| NonZeroU64::new(n).expect("positive credit");
        let mut budget =
            RetryCredit::new(credit(5), 2, credit(2), credit(3)).expect("valid test configuration");
        assert!(!budget.reserve_retry());
        budget.record_success();
        assert!(budget.reserve_retry());
        assert_eq!(budget.available(), 1);
        for _ in 0..5 {
            budget.record_success();
        }
        assert_eq!(budget.available(), 5);
        assert!(budget.reserve_retry());
        assert!(!budget.reserve_retry());
    }
}
