//! Reconcile a declared total against detail quantities.

/// Why a control total failed validation.
#[derive(Debug, PartialEq, Eq)]
pub enum BalanceError {
    /// The sum overflows at this row index.
    Overflow(usize),
    /// The actual quantity differs from the declared quantity.
    Mismatch {
        /// Declared quantity.
        declared: u64,
        /// Sum of detail quantities.
        actual: u64,
    },
}
/// Checks that detail quantities sum exactly to the declared value.
///
/// # Errors
/// Reports arithmetic overflow or the mismatching actual and declared totals.
pub fn balanced_totals(declared: u64, lines: &[u64]) -> Result<(), BalanceError> {
    let actual = lines
        .iter()
        .enumerate()
        .try_fold(0_u64, |sum, (row, &amount)| {
            sum.checked_add(amount).ok_or(BalanceError::Overflow(row))
        })?;
    if actual == declared {
        Ok(())
    } else {
        Err(BalanceError::Mismatch { declared, actual })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reports_actual_mismatching_total() {
        assert_eq!(
            balanced_totals(4, &[2, 3]),
            Err(BalanceError::Mismatch {
                declared: 4,
                actual: 5
            })
        );
    }

    #[test]
    fn zero_and_maximum_exact_totals_pass() {
        assert_eq!(balanced_totals(0, &[]), Ok(()));
        assert_eq!(balanced_totals(u64::MAX, &[u64::MAX, 0]), Ok(()));
    }

    #[test]
    fn overflow_cannot_satisfy_maximum_declared_total() {
        assert_eq!(
            balanced_totals(u64::MAX, &[u64::MAX, 1]),
            Err(BalanceError::Overflow(1))
        );
    }
}
