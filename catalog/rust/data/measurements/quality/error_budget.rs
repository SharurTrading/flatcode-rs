//! Exact failure allowance.

/// Remaining and exceeded counts are mutually exclusive.
#[derive(Debug, PartialEq, Eq)]
pub struct ErrorBudget {
    /// Maximum whole failures allowed.
    pub allowed: u64,
    /// Additional failures possible at this fixed sample count.
    pub remaining: u64,
    /// Observed failures above the limit.
    pub excess: u64,
}
/// Returns none for invalid counts or a target above 100 percent.
#[must_use]
pub fn error_budget(total: u64, failed: u64, required_bps: u16) -> Option<ErrorBudget> {
    if failed > total {
        return None;
    }
    let tolerance = 10000u16.checked_sub(required_bps)?;
    let allowed = u64::try_from(
        u128::from(total)
            .checked_mul(u128::from(tolerance))?
            .checked_div(10000)?,
    )
    .ok()?;
    Some(ErrorBudget {
        allowed,
        remaining: allowed.saturating_sub(failed),
        excess: failed.saturating_sub(allowed),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn contract() {
        assert_eq!(
            error_budget(999, 1, 9990),
            Some(ErrorBudget {
                allowed: 0,
                remaining: 0,
                excess: 1
            })
        );
        assert_eq!(error_budget(1000, 0, 9990).expect("valid").remaining, 1);
        assert_eq!(
            error_budget(u64::MAX, 0, 0).expect("valid").allowed,
            u64::MAX
        );
        assert_eq!(error_budget(0, 1, 0), None);
        assert_eq!(error_budget(0, 0, 10001), None);
    }
}
