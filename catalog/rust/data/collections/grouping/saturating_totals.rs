//! Sum nonnegative contributions once per key, capping each total independently.
//!
//! ```rust
//! use app_components::saturating_totals::saturating_totals;
//! let payments = [(1, 20, false), (1, 10, true), (1, 5, false)];
//! let paid = saturating_totals(payments.into_iter()
//!     .filter(|(_, _, reversed)| !reversed)
//!     .map(|(job, amount, _)| (job, amount)));
//! assert_eq!(paid[&1], 25);
//! ```

use std::collections::BTreeMap;

/// Retain one total per observed key, including explicit zeroes. Every input counts.
/// Use only when totals above the cap are equivalent to the cap.
pub fn saturating_totals<K: Ord>(entries: impl IntoIterator<Item = (K, u64)>) -> BTreeMap<K, u64> {
    let mut totals = BTreeMap::new();
    for (key, amount) in entries {
        let total = totals.entry(key).or_insert(0_u64);
        *total = total.saturating_add(amount);
    }
    totals
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repeated_entries_count_even_when_separated_by_other_keys() {
        let totals = saturating_totals([("east", 7), ("west", 0), ("east", 7)]);
        assert_eq!(totals, BTreeMap::from([("east", 14), ("west", 0)]));
    }

    #[test]
    fn overflow_stays_local_to_one_key() {
        let totals = saturating_totals([(1, u64::MAX), (1, 1), (2, 8), (1, 5)]);
        assert_eq!(totals, BTreeMap::from([(1, u64::MAX), (2, 8)]));
    }

    #[test]
    fn capped_payments_leave_the_same_balance_as_exact_sums() {
        for first in [0, 1, u64::MAX - 1, u64::MAX] {
            for second in [0, 1, 2, u64::MAX] {
                let paid = saturating_totals([(1, first), (1, second)]);
                let exact = u128::from(first) + u128::from(second);
                for charge in [0, 1, 9, u64::MAX] {
                    assert_eq!(
                        u128::from(charge.saturating_sub(paid[&1])),
                        u128::from(charge).saturating_sub(exact)
                    );
                }
            }
        }
    }
}
