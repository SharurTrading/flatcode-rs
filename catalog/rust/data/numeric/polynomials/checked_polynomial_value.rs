//! Evaluate signed integer polynomial coefficients using Horner's method with checked arithmetic.

/// Evaluate signed integer polynomial coefficients using Horner's method with checked arithmetic.
///
/// Coefficients are ascending by degree; an empty coefficient sequence represents zero.
#[must_use]
pub fn checked_polynomial_value(coefficients: &[i64], x: i64) -> Option<i128> {
    coefficients
        .iter()
        .rev()
        .try_fold(0_i128, |value, &coefficient| {
            value
                .checked_mul(i128::from(x))?
                .checked_add(i128::from(coefficient))
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn evaluates_coefficients_in_ascending_degree_order() {
        assert_eq!(checked_polynomial_value(&[2, 3, 4], 5), Some(117));
    }

    #[test]
    fn rejects_overflowing_high_degree_polynomial() {
        assert_eq!(checked_polynomial_value(&[1, 1, 1, 1, 1], i64::MAX), None);
    }
}
