//! A spendable unit budget with capped refunds.

use std::fmt;

/// A spend exceeded the remaining budget; nothing was deducted.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InsufficientBudget {
    /// Units the caller tried to spend.
    pub requested_units: u64,
    /// Units remaining when the spend was rejected.
    pub remaining_units: u64,
}

impl fmt::Display for InsufficientBudget {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("insufficient budget")
    }
}

impl std::error::Error for InsufficientBudget {}

/// A fixed pool of abstract cost units that callers spend and refund.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CostBudget {
    total_units: u64,
    remaining_units: u64,
}

impl CostBudget {
    /// Creates a budget holding `total_units`; zero is a valid empty pool.
    #[must_use]
    pub const fn new(total_units: u64) -> Self {
        Self {
            total_units,
            remaining_units: total_units,
        }
    }

    /// Deducts `units` and returns the remaining balance.
    ///
    /// # Errors
    /// Returns an error without deducting if `units` exceeds the balance.
    /// A zero spend always succeeds.
    pub fn try_spend(&mut self, units: u64) -> Result<u64, InsufficientBudget> {
        if units > self.remaining_units {
            return Err(InsufficientBudget {
                requested_units: units,
                remaining_units: self.remaining_units,
            });
        }
        self.remaining_units = self.remaining_units.saturating_sub(units);
        Ok(self.remaining_units)
    }

    /// Returns `units` to the pool, capped at the total, and reports the balance.
    pub fn refund(&mut self, units: u64) -> u64 {
        // Checked addition keeps an oversized refund at the cap, not wrapped.
        self.remaining_units = self
            .remaining_units
            .checked_add(units)
            .map_or(self.total_units, |sum| sum.min(self.total_units));
        self.remaining_units
    }

    /// Refills to a new total and zeroes the spent amount.
    pub fn reset(&mut self, new_total_units: u64) {
        self.total_units = new_total_units;
        self.remaining_units = new_total_units;
    }

    /// Returns the unspent balance.
    #[must_use]
    pub const fn remaining(&self) -> u64 {
        self.remaining_units
    }

    /// Returns the full pool size.
    #[must_use]
    pub const fn total(&self) -> u64 {
        self.total_units
    }

    /// Returns units spent since creation or the last reset.
    #[must_use]
    pub const fn spent(&self) -> u64 {
        self.total_units.saturating_sub(self.remaining_units)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spend_deducts_and_reports_remaining() {
        let mut budget = CostBudget::new(100);
        assert_eq!(budget.try_spend(30), Ok(70));
        assert_eq!(budget.spent(), 30);
        assert_eq!(budget.total(), 100);
    }

    #[test]
    fn overspend_is_rejected_without_changing_balance() {
        let mut budget = CostBudget::new(10);
        assert_eq!(
            budget.try_spend(11),
            Err(InsufficientBudget {
                requested_units: 11,
                remaining_units: 10
            })
        );
        assert_eq!(budget.remaining(), 10);
        assert_eq!(budget.spent(), 0);
    }

    #[test]
    fn zero_spend_succeeds_on_empty_budget() {
        let mut budget = CostBudget::new(0);
        assert_eq!(budget.try_spend(0), Ok(0));
        assert!(budget.try_spend(1).is_err());
    }

    #[test]
    fn refund_restores_units_up_to_total() {
        let mut budget = CostBudget::new(50);
        assert_eq!(budget.try_spend(50), Ok(0));
        assert_eq!(budget.refund(20), 20);
        assert_eq!(budget.refund(u64::MAX), 50);
        assert_eq!(budget.spent(), 0);
    }

    #[test]
    fn spending_exact_balance_empties_budget() {
        let mut budget = CostBudget::new(7);
        assert_eq!(budget.try_spend(7), Ok(0));
        assert_eq!(budget.remaining(), 0);
        assert_eq!(budget.spent(), 7);
    }

    #[test]
    fn reset_refills_to_new_total() {
        let mut budget = CostBudget::new(10);
        assert_eq!(budget.try_spend(10), Ok(0));
        budget.reset(25);
        assert_eq!(budget.total(), 25);
        assert_eq!(budget.remaining(), 25);
        assert_eq!(budget.spent(), 0);
    }
}
