//! Represent a canonical nonnegative rational number with exact checked arithmetic.

use std::{cmp::Ordering, num::NonZeroU64};

/// Reduced nonnegative rational number.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UnsignedRatio {
    numerator: u64,
    denominator: u64,
}

// Euclidean reduction for widened products.
fn gcd(mut left: u128, mut right: u128) -> Option<u128> {
    while right != 0 {
        (left, right) = (right, left.checked_rem(right)?);
    }
    Some(left)
}

fn reduce(numerator: u128, denominator: u128) -> Option<UnsignedRatio> {
    if denominator == 0 {
        return None;
    }
    let divisor = gcd(numerator, denominator)?;
    Some(UnsignedRatio {
        numerator: u64::try_from(numerator.checked_div(divisor)?).ok()?,
        denominator: u64::try_from(denominator.checked_div(divisor)?).ok()?,
    })
}

impl UnsignedRatio {
    /// Construct a normalized rational value.
    // A positive denominator guarantees a positive common divisor no greater than the denominator.
    #[allow(clippy::arithmetic_side_effects)]
    #[must_use]
    pub fn new(numerator: u64, denominator: NonZeroU64) -> Self {
        let divisor = crate::euclidean_gcd::euclidean_gcd(numerator, denominator.get());
        Self {
            numerator: numerator / divisor,
            denominator: denominator.get() / divisor,
        }
    }

    /// Return the reduced numerator.
    #[must_use]
    pub const fn numerator(self) -> u64 {
        self.numerator
    }

    /// Return the reduced denominator.
    #[must_use]
    pub const fn denominator(self) -> u64 {
        self.denominator
    }

    /// Add two rational values, returning None if the reduced result cannot be represented.
    #[must_use]
    pub fn checked_add(self, other: Self) -> Option<Self> {
        let common = crate::euclidean_gcd::euclidean_gcd(self.denominator, other.denominator);
        let left_factor = u128::from(other.denominator.checked_div(common)?);
        let right_factor = u128::from(self.denominator.checked_div(common)?);
        let left = u128::from(self.numerator).checked_mul(left_factor)?;
        let right = u128::from(other.numerator).checked_mul(right_factor)?;
        reduce(
            left.checked_add(right)?,
            u128::from(self.denominator).checked_mul(left_factor)?,
        )
    }

    /// Multiply two ratios, reducing the widened product before narrowing.
    #[must_use]
    pub fn checked_mul(self, other: Self) -> Option<Self> {
        reduce(
            u128::from(self.numerator).checked_mul(u128::from(other.numerator))?,
            u128::from(self.denominator).checked_mul(u128::from(other.denominator))?,
        )
    }
}

impl Ord for UnsignedRatio {
    // Cross-products of two u64 values fit u128.
    #[allow(clippy::arithmetic_side_effects)]
    fn cmp(&self, other: &Self) -> Ordering {
        let left = u128::from(self.numerator) * u128::from(other.denominator);
        let right = u128::from(other.numerator) * u128::from(self.denominator);
        left.cmp(&right)
    }
}

impl PartialOrd for UnsignedRatio {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn canonicalizes_equivalent_ratios() {
        let a = UnsignedRatio::new(8, NonZeroU64::new(12).expect("positive"));
        let b = UnsignedRatio::new(2, NonZeroU64::new(3).expect("positive"));
        assert_eq!(a, b);
        assert_eq!(UnsignedRatio::new(0, NonZeroU64::MAX).denominator(), 1);
    }

    #[test]
    fn preserves_exact_sum_and_reduces_product_before_narrowing() {
        let third = UnsignedRatio::new(1, NonZeroU64::new(3).expect("positive"));
        assert_eq!(
            third.checked_add(third),
            Some(UnsignedRatio::new(2, NonZeroU64::new(3).expect("positive")))
        );
        let large = UnsignedRatio::new(u64::MAX, NonZeroU64::MIN);
        let reciprocal = UnsignedRatio::new(1, NonZeroU64::MAX);
        assert_eq!(
            large.checked_mul(reciprocal),
            Some(UnsignedRatio::new(1, NonZeroU64::MIN))
        );
    }

    #[test]
    fn orders_large_ratios_exactly_and_reports_overflow() {
        let large = UnsignedRatio::new(u64::MAX, NonZeroU64::MIN);
        let small = UnsignedRatio::new(u64::MAX - 1, NonZeroU64::MAX);
        assert!(large > small);
        assert_eq!(large.checked_add(large), None);
    }
}
