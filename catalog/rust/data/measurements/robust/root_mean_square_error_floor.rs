//! Calculate the floor of the root mean square error for equal-length integer samples.

/// Calculate the floor of the root mean square error for equal-length integer samples.
///
/// Rejects empty samples or length mismatches; uses widened integer squared errors.
// Squared u32 differences summed over a slice fit u128 on supported hosts; sample count is nonzero.
#[allow(clippy::arithmetic_side_effects)]
#[must_use]
pub fn root_mean_square_error_floor(actual: &[i32], expected: &[i32]) -> Option<u64> {
    if actual.is_empty() || actual.len() != expected.len() {
        return None;
    }
    let squared: u128 = actual
        .iter()
        .zip(expected)
        .map(|(&a, &b)| u128::from(a.abs_diff(b)).pow(2))
        .sum();
    let mean = squared / actual.len() as u128;
    u64::try_from(mean.isqrt()).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn computes_root_mean_square() {
        assert_eq!(root_mean_square_error_floor(&[3, -3], &[0, 1]), Some(3));
    }

    #[test]
    fn rejects_mismatched_samples() {
        assert_eq!(root_mean_square_error_floor(&[1, 2], &[1]), None);
    }
}
