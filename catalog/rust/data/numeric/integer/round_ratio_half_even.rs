//! Round a nonnegative rational value to the nearest integer, ties to even.

/// Round a nonnegative rational value to the nearest integer, ties to even.
///
/// Units must be common; compares remainder to its complement to avoid doubling overflow.
// The complement is nonnegative, and rounding by one occurs only for a quotient below the numerator.
#[allow(clippy::arithmetic_side_effects)]
#[must_use]
pub fn round_ratio_half_even(numerator: u64, denominator: std::num::NonZeroU64) -> u64 {
    let divisor = denominator.get();
    let quotient = numerator / divisor;
    let remainder = numerator % divisor;
    match remainder.cmp(&(divisor - remainder)) {
        std::cmp::Ordering::Less => quotient,
        std::cmp::Ordering::Equal => quotient + quotient % 2,
        std::cmp::Ordering::Greater => quotient + 1,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ties_choose_even_neighbors() {
        assert_eq!(
            [
                round_ratio_half_even(5, std::num::NonZeroU64::new(2).expect("positive")),
                round_ratio_half_even(7, std::num::NonZeroU64::new(2).expect("positive"))
            ],
            [2, 4]
        );
    }

    #[test]
    fn compares_remainders_without_doubling() {
        assert_eq!(
            round_ratio_half_even(
                u64::MAX - 1,
                std::num::NonZeroU64::new(u64::MAX).expect("positive")
            ),
            1
        );
    }
}
