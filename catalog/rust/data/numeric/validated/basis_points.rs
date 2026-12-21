//! Represent a validated percentage in basis points and apply it exactly to unsigned quantities.

/// Invalid value outside the basis-point percentage range.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InvalidBasisPoints(pub u16);

/// Percentage with an invariant of 0 through 10000 basis points.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct BasisPoints(u16);

impl TryFrom<u16> for BasisPoints {
    type Error = InvalidBasisPoints;
    fn try_from(value: u16) -> Result<Self, Self::Error> {
        if value <= 10_000 {
            Ok(Self(value))
        } else {
            Err(InvalidBasisPoints(value))
        }
    }
}

impl BasisPoints {
    /// Return the exact stored basis points.
    #[must_use]
    pub const fn get(self) -> u16 {
        self.0
    }

    /// Return the proportion remaining to one hundred percent.
    // Construction validates the upper bound.
    #[allow(clippy::arithmetic_side_effects)]
    #[must_use]
    pub const fn complement(self) -> Self {
        Self(10_000_u16 - self.0)
    }

    /// Apply the proportion and round down to whole units.
    // The validated percentage is at most one, so the widened result fits u64.
    #[allow(clippy::arithmetic_side_effects, clippy::cast_possible_truncation)]
    #[must_use]
    pub fn apply_floor(self, amount: u64) -> u64 {
        (u128::from(amount) * u128::from(self.0) / 10_000) as u64
    }

    /// Apply the proportion and round up to whole units.
    // A validated percentage of at most one cannot round beyond the original amount.
    #[allow(clippy::arithmetic_side_effects, clippy::cast_possible_truncation)]
    #[must_use]
    pub fn apply_ceil(self, amount: u64) -> u64 {
        (u128::from(amount) * u128::from(self.0)).div_ceil(10_000) as u64
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_percentage_invariant_and_complement() {
        assert_eq!(
            BasisPoints::try_from(10_001),
            Err(InvalidBasisPoints(10_001))
        );
        assert_eq!(
            BasisPoints::try_from(2_500)
                .expect("valid")
                .complement()
                .get(),
            7_500
        );
    }

    #[test]
    fn uses_explicit_rounding_and_widened_arithmetic() {
        let share = BasisPoints::try_from(3_333).expect("valid");
        assert_eq!(share.apply_floor(10), 3);
        assert_eq!(share.apply_ceil(10), 4);
        let full = BasisPoints::try_from(10_000).expect("valid");
        assert_eq!(full.apply_floor(u64::MAX), u64::MAX);
        assert_eq!(full.apply_ceil(u64::MAX), u64::MAX);
    }
}
