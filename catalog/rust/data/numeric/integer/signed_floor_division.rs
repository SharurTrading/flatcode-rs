//! Divide signed integers with rounding toward negative infinity.

/// Divide signed integers with rounding toward negative infinity.
///
/// Accepts either divisor sign; returns None when the quotient cannot fit.
#[must_use]
pub fn signed_floor_division(value: i64, divisor: std::num::NonZeroI64) -> Option<i64> {
    let divisor = divisor.get();
    let quotient = value.checked_div(divisor)?;
    let remainder = value.checked_rem(divisor)?;
    if remainder != 0 && (remainder < 0) != (divisor < 0) {
        quotient.checked_sub(1)
    } else {
        Some(quotient)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn floors_mixed_sign_values() {
        assert_eq!(
            [
                signed_floor_division(-7, std::num::NonZeroI64::new(3).expect("nonzero")),
                signed_floor_division(7, std::num::NonZeroI64::new(-3).expect("nonzero"))
            ],
            [Some(-3), Some(-3)]
        );
    }

    #[test]
    fn rejects_minimum_divided_by_negative_one() {
        assert_eq!(
            signed_floor_division(i64::MIN, std::num::NonZeroI64::new(-1).expect("nonzero")),
            None
        );
    }
}
