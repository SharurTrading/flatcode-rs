//! A period allowance with bounded carryover from its immediate predecessor.
/// A caller-defined period quota with bounded unused carryover.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct QuotaRollover {
    allowance: u64,
    carry_cap: u64,
    period: u64,
    remaining: u64,
}
impl QuotaRollover {
    /// Starts with a fresh allowance. Rejects an unrepresentable combined cap.
    #[must_use]
    pub fn new(allowance: u64, carry_cap: u64, period: u64) -> Option<Self> {
        allowance.checked_add(carry_cap)?;
        Some(Self {
            allowance,
            carry_cap,
            period,
            remaining: allowance,
        })
    }
    /// Spend expiring credit before the current allowance. Only the unused
    /// base allowance of the immediately preceding period can carry forward.
    /// A rejected spend advances a valid period without deducting any quota.
    pub fn spend(&mut self, period: u64, amount: u64) -> bool {
        let Some(elapsed) = period.checked_sub(self.period) else {
            return false;
        };
        if elapsed > 0 {
            let unused = if elapsed == 1 {
                self.remaining.min(self.allowance)
            } else {
                self.allowance
            };
            self.remaining = self.allowance.saturating_add(unused.min(self.carry_cap));
            self.period = period;
        }
        let Some(remaining) = self.remaining.checked_sub(amount) else {
            return false;
        };
        self.remaining = remaining;
        true
    }
    /// Returns available quota in the current observed period.
    #[must_use]
    pub fn remaining(&self) -> u64 {
        self.remaining
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn carries_only_unused_amount_up_to_limit() {
        let mut quota = QuotaRollover::new(10, 3, 0).expect("valid cap");
        assert!(quota.spend(0, 8));
        assert!(quota.spend(1, 11));
        assert_eq!(quota.remaining(), 1);
        assert!(quota.spend(4, 13));
        assert_eq!(quota.remaining(), 0);
    }
    #[test]
    fn rejected_spend_advances_period_without_deducting() {
        let mut quota = QuotaRollover::new(10, 2, 0).expect("valid cap");
        assert!(!quota.spend(1, 13));
        assert_eq!(quota.remaining(), 12);
        assert!(!quota.spend(0, 1));
        assert_eq!(quota.remaining(), 12);
    }
    #[test]
    fn observing_idle_periods_never_extends_the_life_of_carryover() {
        let mut skipped = QuotaRollover::new(10, 30, 0).expect("valid cap");
        let mut observed = skipped;
        assert!(observed.spend(1, 0));
        assert_eq!(observed.remaining(), 20);

        for quota in [&mut observed, &mut skipped] {
            assert!(!quota.spend(2, 21));
            assert_eq!(quota.remaining(), 20);
            assert!(!quota.spend(3, 21));
            assert_eq!(quota.remaining(), 20);
            assert!(quota.spend(3, 20));
        }
        assert_eq!(observed, skipped);
    }

    #[test]
    fn spending_consumes_expiring_credit_before_the_current_allowance() {
        let mut quota = QuotaRollover::new(10, 30, 0).expect("valid cap");
        assert!(quota.spend(1, 4));
        assert!(quota.spend(2, 13));
        assert_eq!(quota.remaining(), 7);
        assert!(quota.spend(3, 17));
        assert_eq!(quota.remaining(), 0);
    }

    #[test]
    fn rejects_overflow_and_supports_exact_maximum_cap() {
        assert_eq!(QuotaRollover::new(u64::MAX, 1, 0), None);
        let mut quota = QuotaRollover::new(u64::MAX, 0, u64::MAX).expect("valid cap");
        assert!(quota.spend(u64::MAX, u64::MAX));
        assert_eq!(quota.remaining(), 0);
    }
}
