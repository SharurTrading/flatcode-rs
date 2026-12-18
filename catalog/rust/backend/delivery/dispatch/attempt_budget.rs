//! Bound admitted delivery attempts independently of retry timing.

use std::num::NonZeroU64;

/// Counts every dispatch attempt, including the first.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AttemptBudget {
    used: u64,
    maximum: NonZeroU64,
}

impl AttemptBudget {
    /// Creates an unused attempt budget.
    #[must_use]
    pub fn new(maximum: NonZeroU64) -> Self {
        Self { used: 0, maximum }
    }

    /// Returns the next attempt number, consuming its slot.
    pub fn begin(&mut self) -> Option<NonZeroU64> {
        if self.exhausted() {
            return None;
        }
        let attempt = NonZeroU64::new(self.used.checked_add(1)?)?;
        self.used = attempt.get();
        Some(attempt)
    }

    /// Whether every configured attempt has been consumed.
    #[must_use]
    pub fn exhausted(&self) -> bool {
        self.used == self.maximum.get()
    }

    /// Number of attempts started so far.
    #[must_use]
    pub fn used(&self) -> u64 {
        self.used
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_attempts_until_exhausted() {
        let mut budget = AttemptBudget::new(NonZeroU64::new(2).expect("nonzero test input"));
        assert_eq!(budget.used(), 0);
        assert_eq!(budget.begin(), Some(NonZeroU64::MIN));
        assert!(!budget.exhausted());
        assert_eq!(budget.begin().expect("attempt remains").get(), 2);
        assert!(budget.exhausted());
        assert_eq!(budget.begin(), None);
        assert_eq!(budget.used(), 2);
    }

    #[test]
    fn maximum_attempt_count_stops_without_overflow() {
        let mut boundary = AttemptBudget {
            used: u64::MAX.saturating_sub(1),
            maximum: NonZeroU64::new(u64::MAX).expect("nonzero test input"),
        };
        assert_eq!(boundary.begin().expect("attempt remains").get(), u64::MAX);
        assert_eq!(boundary.begin(), None);
    }
}
