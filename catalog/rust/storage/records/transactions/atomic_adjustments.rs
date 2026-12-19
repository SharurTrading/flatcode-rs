//! Atomic in-memory adjustment of multiple nonnegative balances.
use std::collections::BTreeMap;

/// Adjustment rejection.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AdjustmentError {
    /// An account does not exist.
    MissingAccount,
    /// An intermediate balance falls outside the unsigned range.
    OutOfRange,
}

/// Applies changes in order, requiring each intermediate balance to fit in
/// an unsigned 64-bit value.
/// # Errors
/// Missing accounts and range errors leave all original balances untouched.
pub fn atomic_adjustments<K: Ord>(
    records: &mut BTreeMap<K, u64>,
    changes: &[(K, i64)],
) -> Result<(), AdjustmentError> {
    let mut staged = BTreeMap::new();
    for (key, delta) in changes {
        let previous = staged
            .get(key)
            .or_else(|| records.get(key))
            .ok_or(AdjustmentError::MissingAccount)?;
        let next = previous
            .checked_add_signed(*delta)
            .ok_or(AdjustmentError::OutOfRange)?;
        staged.insert(key, next);
    }
    for (key, balance) in staged {
        if let Some(current) = records.get_mut(key) {
            *current = balance;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn repeated_account_adjustments_use_staged_balance() {
        let mut records = BTreeMap::from([("a", 5), ("b", 0)]);
        assert_eq!(
            atomic_adjustments(&mut records, &[("a", -2), ("b", 2), ("a", -3), ("b", 3)]),
            Ok(())
        );
        assert_eq!(records, BTreeMap::from([("a", 0), ("b", 5)]));
    }
    #[test]
    fn empty_adjustment_changes_nothing() {
        let mut records = BTreeMap::from([("a", u64::MAX)]);
        assert_eq!(atomic_adjustments(&mut records, &[]), Ok(()));
        assert_eq!(records.get("a"), Some(&u64::MAX));
    }
    #[test]
    fn missing_or_overdrawn_balance_rolls_back_prior_adjustments() {
        let mut records = BTreeMap::from([("a", 5), ("b", u64::MAX)]);
        assert_eq!(
            atomic_adjustments(&mut records, &[("a", -5), ("b", 1)]),
            Err(AdjustmentError::OutOfRange)
        );
        assert_eq!(
            atomic_adjustments(&mut records, &[("a", -5), ("a", -1)]),
            Err(AdjustmentError::OutOfRange)
        );
        assert_eq!(
            atomic_adjustments(&mut records, &[("a", -5), ("c", 1)]),
            Err(AdjustmentError::MissingAccount)
        );
        assert_eq!(records, BTreeMap::from([("a", 5), ("b", u64::MAX)]));
    }
}
