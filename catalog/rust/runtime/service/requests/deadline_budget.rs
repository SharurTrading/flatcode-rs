//! Remaining-time budget for one deadline, in caller-supplied clock ticks.

/// A time budget starting at one tick and lasting a fixed tick count.
///
/// The budget is expired once the current tick reaches the deadline, so
/// a zero-tick budget is already expired at its start tick.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DeadlineBudget {
    start_tick: u64,
    budget_ticks: u64,
}

impl DeadlineBudget {
    /// Creates a budget starting at `start_tick` lasting `budget_ticks`.
    #[must_use]
    pub fn new(start_tick: u64, budget_ticks: u64) -> Self {
        Self {
            start_tick,
            budget_ticks,
        }
    }

    /// Returns the tick at which this budget started.
    #[must_use]
    pub fn start_tick(&self) -> u64 {
        self.start_tick
    }

    /// Returns the total ticks granted to this budget.
    #[must_use]
    pub fn budget_ticks(&self) -> u64 {
        self.budget_ticks
    }

    /// Returns the tick at which the budget expires, saturating on overflow.
    #[must_use]
    pub fn deadline_tick(&self) -> u64 {
        self.start_tick.saturating_add(self.budget_ticks)
    }

    /// Returns ticks left at `now_tick`, saturating at 0 past the deadline.
    #[must_use]
    pub fn remaining_ticks(&self, now_tick: u64) -> u64 {
        self.deadline_tick().saturating_sub(now_tick)
    }

    /// Returns whether `now_tick` has reached or passed the deadline.
    #[must_use]
    pub fn is_expired(&self, now_tick: u64) -> bool {
        now_tick >= self.deadline_tick()
    }

    /// Returns ticks elapsed since the start, saturating at 0 before it.
    #[must_use]
    pub fn elapsed_ticks(&self, now_tick: u64) -> u64 {
        now_tick.saturating_sub(self.start_tick)
    }

    /// Carves a child budget starting at `now_tick` from what remains.
    ///
    /// The child receives the remaining ticks minus `reserve_ticks` kept
    /// for the caller, and shares this budget's deadline after the
    /// reserve. Returns `None` when the remainder does not exceed the
    /// reserve, including once this budget has expired.
    #[must_use]
    pub fn child_budget(&self, now_tick: u64, reserve_ticks: u64) -> Option<Self> {
        let remaining = self.remaining_ticks(now_tick);
        if remaining <= reserve_ticks {
            return None;
        }
        Some(Self::new(now_tick, remaining.saturating_sub(reserve_ticks)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deadline_is_start_plus_budget_saturating() {
        let budget = DeadlineBudget::new(100, 50);
        assert_eq!(budget.start_tick(), 100);
        assert_eq!(budget.budget_ticks(), 50);
        assert_eq!(budget.deadline_tick(), 150);
        let huge = DeadlineBudget::new(u64::MAX - 10, 50);
        assert_eq!(huge.deadline_tick(), u64::MAX);
        assert_eq!(huge.remaining_ticks(u64::MAX - 10), 10);
    }

    #[test]
    fn remaining_ticks_saturates_at_and_past_deadline() {
        let budget = DeadlineBudget::new(100, 50);
        assert_eq!(budget.remaining_ticks(100), 50);
        assert_eq!(budget.remaining_ticks(140), 10);
        assert_eq!(budget.remaining_ticks(150), 0);
        assert_eq!(budget.remaining_ticks(9_999), 0);
    }

    #[test]
    fn expiry_starts_exactly_at_the_deadline_tick() {
        let budget = DeadlineBudget::new(100, 50);
        assert!(!budget.is_expired(100));
        assert!(!budget.is_expired(149));
        assert!(budget.is_expired(150));
        assert!(budget.is_expired(151));
    }

    #[test]
    fn zero_budget_expires_at_its_start_tick() {
        let budget = DeadlineBudget::new(42, 0);
        assert_eq!(budget.deadline_tick(), 42);
        assert_eq!(budget.remaining_ticks(42), 0);
        assert!(budget.is_expired(42));
        assert_eq!(budget.child_budget(42, 0), None);
    }

    #[test]
    fn elapsed_ticks_saturates_before_the_start() {
        let budget = DeadlineBudget::new(100, 50);
        assert_eq!(budget.elapsed_ticks(40), 0);
        assert_eq!(budget.elapsed_ticks(100), 0);
        assert_eq!(budget.elapsed_ticks(135), 35);
        assert_eq!(budget.elapsed_ticks(500), 400);
    }

    #[test]
    fn child_budget_starts_now_and_keeps_the_reserve() {
        let budget = DeadlineBudget::new(100, 50);
        let child = budget
            .child_budget(120, 10)
            .expect("remainder exceeds the reserve");
        assert_eq!(child, DeadlineBudget::new(120, 20));
        assert_eq!(child.deadline_tick(), 140);
        assert_eq!(child.remaining_ticks(120), 20);
        assert_eq!(budget, DeadlineBudget::new(100, 50));
    }

    #[test]
    fn child_budget_is_none_when_reserve_covers_the_remainder() {
        let budget = DeadlineBudget::new(100, 50);
        assert_eq!(budget.child_budget(140, 10), None);
        assert_eq!(budget.child_budget(140, 11), None);
        assert_eq!(
            budget.child_budget(140, 9),
            Some(DeadlineBudget::new(140, 1))
        );
        assert_eq!(budget.child_budget(150, 0), None);
        assert_eq!(budget.remaining_ticks(140), 10);
    }
}
