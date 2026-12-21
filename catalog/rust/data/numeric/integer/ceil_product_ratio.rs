//! Compute the ceiling of a product divided by a nonzero divisor.

/// Compute the ceiling of a product divided by a nonzero divisor.
///
/// Uses a widened intermediate and returns None if the rounded result exceeds u64.
#[must_use]
pub fn ceil_product_ratio(left: u64, right: u64, divisor: std::num::NonZeroU64) -> Option<u64> {
    let numerator = u128::from(left).checked_mul(u128::from(right))?;
    let rounded = numerator.div_ceil(u128::from(divisor.get()));
    u64::try_from(rounded).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rounds_fraction_up() {
        assert_eq!(
            ceil_product_ratio(7, 3, std::num::NonZeroU64::new(2).expect("positive")),
            Some(11)
        );
    }

    #[test]
    fn handles_wide_products() {
        assert_eq!(
            ceil_product_ratio(
                u64::MAX,
                u64::MAX,
                std::num::NonZeroU64::new(u64::MAX).expect("positive")
            ),
            Some(u64::MAX)
        );
    }

    #[test]
    fn rejects_wide_result() {
        assert_eq!(
            ceil_product_ratio(u64::MAX, 2, std::num::NonZeroU64::MIN),
            None
        );
    }

    #[test]
    fn a_zero_factor_never_rounds_up_to_one() {
        assert_eq!(
            ceil_product_ratio(0, u64::MAX, std::num::NonZeroU64::MIN),
            Some(0)
        );
    }
}
