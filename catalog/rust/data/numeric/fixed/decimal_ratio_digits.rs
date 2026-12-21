//! Expand an unsigned rational quantity into a whole part and bounded decimal digits without floating-point arithmetic.

/// Expand an unsigned rational quantity into a whole part and bounded decimal digits without floating-point arithmetic.
///
/// Returns exactly the requested number of fractional digits, truncating without rounding.
/// Returns `None` if precision exceeds the caller's budget or the allocation cannot be reserved.
#[must_use]
pub fn decimal_ratio_digits(
    numerator: u64,
    denominator: std::num::NonZeroU64,
    digits: usize,
    max_digits: usize,
) -> Option<(u64, Vec<u8>)> {
    if digits > max_digits {
        return None;
    }
    let divisor = u128::from(denominator.get());
    let numerator = u128::from(numerator);
    let whole = u64::try_from(numerator.checked_div(divisor)?).ok()?;
    let mut remainder = numerator.checked_rem(divisor)?;
    let mut result = Vec::new();
    result.try_reserve_exact(digits).ok()?;
    for _ in 0..digits {
        remainder = remainder.checked_mul(10)?;
        result.push(u8::try_from(remainder.checked_div(divisor)?).ok()?);
        remainder = remainder.checked_rem(divisor)?;
    }
    Some((whole, result))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn expands_repeating_fraction_to_requested_precision() {
        assert_eq!(
            decimal_ratio_digits(5, std::num::NonZeroU64::new(3).expect("positive"), 4, 4),
            Some((1, vec![6, 6, 6, 6]))
        );
    }

    #[test]
    fn rejects_precision_above_budget() {
        assert_eq!(
            decimal_ratio_digits(1, std::num::NonZeroU64::MIN, 6, 5),
            None
        );
    }

    #[test]
    fn rejects_unrepresentable_digit_capacity_within_budget() {
        assert_eq!(
            decimal_ratio_digits(1, std::num::NonZeroU64::MIN, usize::MAX, usize::MAX),
            None
        );
    }
}
