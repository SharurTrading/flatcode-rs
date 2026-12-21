//! Return numerator and positive denominator of the exact least-squares slope.

/// Return numerator and positive denominator of the exact least-squares slope.
///
/// Requires at least two distinct x positions; repeated x values otherwise count normally; checked accumulations reject unrepresentable moments.
#[must_use]
pub fn linear_regression_integer_moments(points: &[(i32, i32)]) -> Option<(i128, i128)> {
    let n = i128::try_from(points.len()).ok()?;
    let (mut x_sum, mut y_sum, mut square_sum, mut product_sum) = (0_i128, 0_i128, 0_i128, 0_i128);
    for &(x, y) in points {
        let (x, y) = (i128::from(x), i128::from(y));
        x_sum = x_sum.checked_add(x)?;
        y_sum = y_sum.checked_add(y)?;
        square_sum = square_sum.checked_add(x.checked_mul(x)?)?;
        product_sum = product_sum.checked_add(x.checked_mul(y)?)?;
    }
    let numerator = n
        .checked_mul(product_sum)?
        .checked_sub(x_sum.checked_mul(y_sum)?)?;
    let denominator = n
        .checked_mul(square_sum)?
        .checked_sub(x_sum.checked_mul(x_sum)?)?;
    (denominator > 0).then_some((numerator, denominator))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recovers_exact_slope_numerator_and_denominator() {
        assert_eq!(
            linear_regression_integer_moments(&[(0, 1), (1, 3), (2, 5)]),
            Some((12, 6))
        );
    }

    #[test]
    fn rejects_degenerate_x_values() {
        assert_eq!(linear_regression_integer_moments(&[(1, 2), (1, 3)]), None);
    }
}
