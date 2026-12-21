//! Construct exact derivative coefficients for an integer polynomial.

/// Construct exact derivative coefficients for an integer polynomial.
///
/// Coefficients are ascending by degree; constants and the empty polynomial have an empty derivative.
#[must_use]
pub fn checked_polynomial_derivative(coefficients: &[i64]) -> Option<Vec<i128>> {
    coefficients
        .iter()
        .enumerate()
        .skip(1)
        .map(|(degree, &coefficient)| {
            i128::from(coefficient).checked_mul(i128::try_from(degree).ok()?)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn multiplies_each_nonconstant_coefficient_by_degree() {
        assert_eq!(
            checked_polynomial_derivative(&[3, -2, 5, 4]),
            Some(vec![-2, 10, 12])
        );
    }

    #[test]
    fn handles_constant_and_empty_polynomials() {
        assert_eq!(
            [
                checked_polynomial_derivative(&[9]),
                checked_polynomial_derivative(&[])
            ],
            [Some(vec![]), Some(vec![])]
        );
    }
}
