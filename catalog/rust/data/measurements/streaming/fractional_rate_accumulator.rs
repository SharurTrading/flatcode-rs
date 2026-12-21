//! Accumulate an exact rational rate over integer time increments while carrying fractional remainder.

use std::num::NonZeroU64;

/// Rational rate state with a carried remainder.
pub struct FractionalRateAccumulator {
    numerator: u64,
    denominator: NonZeroU64,
    remainder: u64,
}

impl FractionalRateAccumulator {
    /// Create a rate accumulator with no accrued fraction.
    #[must_use]
    pub const fn new(numerator: u64, denominator: NonZeroU64) -> Self {
        Self {
            numerator,
            denominator,
            remainder: 0,
        }
    }

    /// Accumulate elapsed ticks and return newly produced whole units.
    ///
    /// Returns None without changing the remainder if the whole amount cannot fit u64.
    pub fn advance(&mut self, ticks: u64) -> Option<u64> {
        let total = u128::from(self.numerator)
            .checked_mul(u128::from(ticks))?
            .checked_add(u128::from(self.remainder))?;
        let denominator = u128::from(self.denominator.get());
        let emitted = u64::try_from(total.checked_div(denominator)?).ok()?;
        let remainder = u64::try_from(total.checked_rem(denominator)?).ok()?;
        self.remainder = remainder;
        Some(emitted)
    }

    /// Return the carried fractional numerator in denominator-relative units.
    #[must_use]
    pub const fn remainder(&self) -> u64 {
        self.remainder
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn carries_fraction_across_independent_steps() {
        let mut rate = FractionalRateAccumulator::new(2, NonZeroU64::new(3).expect("positive"));
        assert_eq!(
            [rate.advance(1), rate.advance(1), rate.advance(1)],
            [Some(0), Some(1), Some(1)]
        );
        assert_eq!(rate.remainder(), 0);
    }

    #[test]
    fn matches_single_advance_when_outputs_fit() {
        let divisor = NonZeroU64::new(7).expect("positive");
        let mut split = FractionalRateAccumulator::new(3, divisor);
        let mut full = FractionalRateAccumulator::new(3, divisor);
        let a = split.advance(8).expect("fits");
        let b = split.advance(13).expect("fits");
        assert_eq!(a.checked_add(b), full.advance(21));
        assert_eq!(split.remainder(), full.remainder());
    }

    #[test]
    fn rejects_overflow_without_changing_remainder() {
        let mut rate =
            FractionalRateAccumulator::new(u64::MAX, NonZeroU64::new(2).expect("positive"));
        assert!(rate.advance(1).is_some());
        assert_eq!(rate.remainder(), 1);
        assert_eq!(rate.advance(u64::MAX), None);
        assert_eq!(rate.remainder(), 1);
    }
}
