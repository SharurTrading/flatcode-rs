//! Exact integer online sum and sum-of-squares accumulator with zero float drift.
//!
//! Uses checked `i128` and `u128` arithmetic to maintain `count`, `sum`, and
//! `sum_sq`, exposing the exact variance numerator `n * sum_sq - sum^2` across
//! arbitrary `push` and `retract` operations.
//!
//! ```rust
//! use app_components::moving_variance_i128::MovingVariance;
//!
//! let mut acc = MovingVariance::default();
//! assert_eq!(acc.push(2), Ok(()));
//! assert_eq!(acc.push(4), Ok(()));
//! assert_eq!(acc.push(4), Ok(()));
//! assert_eq!(acc.push(4), Ok(()));
//! assert_eq!(acc.count(), 4);
//! assert_eq!(acc.sum(), 14);
//! assert_eq!(acc.variance_numerator(), Ok(12));
//! ```

use std::{error::Error, fmt};

/// Error returned when an accumulator update or query cannot be represented
/// exactly or would violate a mathematical invariant.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VarianceError {
    /// Updating `count`, `sum`, or `sum_sq` or computing `n * sum_sq - sum^2`
    /// overflowed widened integer bounds.
    Overflow,
    /// Attempted to retract from an empty accumulator.
    EmptyRetract,
    /// Retracting the supplied value would make `sum_sq` negative or violate
    /// Cauchy-Schwarz (`n * sum_sq >= sum^2`), indicating it was not present.
    InvalidRetract,
}

impl fmt::Display for VarianceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Overflow => write!(f, "integer variance accumulator overflow"),
            Self::EmptyRetract => write!(f, "cannot retract from an empty accumulator"),
            Self::InvalidRetract => write!(f, "retraction violates variance invariants"),
        }
    }
}

impl Error for VarianceError {}

/// Exact online variance accumulator over `i64` observations.
///
/// Callers invoking [`Self::retract`] must pass only values previously added
/// via [`Self::push`]. Failed operations leave the accumulator unchanged.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MovingVariance {
    count: u64,
    sum: i128,
    sum_sq: u128,
}

impl MovingVariance {
    /// Adds `value` using checked widened integer arithmetic.
    ///
    /// # Errors
    /// Returns [`VarianceError::Overflow`] without mutating state if `count`,
    /// `sum`, or `sum_sq` would overflow.
    pub fn push(&mut self, value: i64) -> Result<(), VarianceError> {
        let wide = i128::from(value);
        let mag = wide.unsigned_abs();
        let sq = mag.checked_mul(mag).ok_or(VarianceError::Overflow)?;
        let next_count = self.count.checked_add(1).ok_or(VarianceError::Overflow)?;
        let next_sum = self.sum.checked_add(wide).ok_or(VarianceError::Overflow)?;
        let next_sum_sq = self.sum_sq.checked_add(sq).ok_or(VarianceError::Overflow)?;
        self.count = next_count;
        self.sum = next_sum;
        self.sum_sq = next_sum_sq;
        Ok(())
    }

    /// Removes a previously pushed `value` using checked widened arithmetic.
    ///
    /// # Errors
    /// Returns [`VarianceError::EmptyRetract`] when empty,
    /// [`VarianceError::Overflow`] if `sum` underflows/overflows, or
    /// [`VarianceError::InvalidRetract`] if `sum_sq` or Cauchy-Schwarz fails.
    pub fn retract(&mut self, value: i64) -> Result<(), VarianceError> {
        if self.count == 0 {
            return Err(VarianceError::EmptyRetract);
        }
        let wide = i128::from(value);
        let mag = wide.unsigned_abs();
        let sq = mag.checked_mul(mag).ok_or(VarianceError::Overflow)?;
        let next_count = self
            .count
            .checked_sub(1)
            .ok_or(VarianceError::EmptyRetract)?;
        let next_sum = self.sum.checked_sub(wide).ok_or(VarianceError::Overflow)?;
        let next_sum_sq = self
            .sum_sq
            .checked_sub(sq)
            .ok_or(VarianceError::InvalidRetract)?;

        if next_count == 0 && (next_sum != 0 || next_sum_sq != 0) {
            return Err(VarianceError::InvalidRetract);
        }
        if next_count > 0 {
            let abs_sum = next_sum.unsigned_abs();
            if let (Some(lhs), Some(rhs)) = (
                u128::from(next_count).checked_mul(next_sum_sq),
                abs_sum.checked_mul(abs_sum),
            ) && lhs < rhs
            {
                return Err(VarianceError::InvalidRetract);
            }
        }

        self.count = next_count;
        self.sum = next_sum;
        self.sum_sq = next_sum_sq;
        Ok(())
    }

    /// Returns the number of live observations.
    #[must_use]
    pub const fn count(&self) -> u64 {
        self.count
    }

    /// Returns the exact signed sum (`i128`) of all live observations.
    #[must_use]
    pub const fn sum(&self) -> i128 {
        self.sum
    }

    /// Returns the exact unsigned sum of squares (`u128`).
    #[must_use]
    pub const fn sum_sq(&self) -> u128 {
        self.sum_sq
    }

    /// Returns the exact variance numerator `n * sum_sq - sum^2`.
    ///
    /// Population variance is `numerator / n^2`; sample variance is
    /// `numerator / (n * (n - 1))`. Returns `Ok(0)` when `count <= 1`.
    ///
    /// # Errors
    /// Returns [`VarianceError::Overflow`] if `n * sum_sq` or `sum^2` exceeds
    /// `u128::MAX`.
    pub fn variance_numerator(&self) -> Result<u128, VarianceError> {
        if self.count <= 1 {
            return Ok(0);
        }
        let lhs = u128::from(self.count)
            .checked_mul(self.sum_sq)
            .ok_or(VarianceError::Overflow)?;
        let abs_sum = self.sum.unsigned_abs();
        let rhs = abs_sum
            .checked_mul(abs_sum)
            .ok_or(VarianceError::Overflow)?;
        lhs.checked_sub(rhs).ok_or(VarianceError::Overflow)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_exact_reference_across_pushes_and_retractions_with_large_offset() {
        let base = 1_000_000_000_i64;
        let samples = [
            base,
            base.saturating_add(1),
            base.saturating_add(2),
            base.saturating_add(3),
        ];
        let mut acc = MovingVariance::default();
        for &val in &samples {
            assert_eq!(acc.push(val), Ok(()));
        }
        // Shift invariance: variance numerator matches [0, 1, 2, 3] => 4*14 - 6^2 = 20.
        assert_eq!(acc.count(), 4);
        assert_eq!(acc.variance_numerator(), Ok(20));

        assert_eq!(acc.retract(samples[0]), Ok(()));
        // Remaining [1, 2, 3] => 3*14 - 6^2 = 6.
        assert_eq!(acc.count(), 3);
        assert_eq!(acc.variance_numerator(), Ok(6));
    }

    #[test]
    fn rejects_empty_and_invalid_retractions_without_mutating_state() {
        let mut acc = MovingVariance::default();
        assert_eq!(acc.retract(1), Err(VarianceError::EmptyRetract));
        assert_eq!(acc.variance_numerator(), Ok(0));

        assert_eq!(acc.push(5), Ok(()));
        assert_eq!(acc.retract(99), Err(VarianceError::InvalidRetract));
        assert_eq!(acc.retract(4), Err(VarianceError::InvalidRetract));
        assert_eq!(acc.count(), 1);
        assert_eq!(acc.sum(), 5);
        assert_eq!(acc.sum_sq(), 25);
        assert_eq!(acc.variance_numerator(), Ok(0));
    }

    #[test]
    fn detects_overflow_cleanly_at_extreme_i64_values() {
        let mut acc = MovingVariance::default();
        assert_eq!(acc.push(i64::MIN), Ok(()));
        assert_eq!(acc.push(i64::MIN), Ok(()));
        assert_eq!(acc.variance_numerator(), Err(VarianceError::Overflow));
        assert_eq!(acc.push(i64::MIN), Ok(()));
        assert_eq!(acc.push(i64::MIN), Err(VarianceError::Overflow));
        assert_eq!(acc.count(), 3);
    }
}
