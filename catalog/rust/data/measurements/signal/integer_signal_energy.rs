//! Calculate total squared energy of signed integer samples.

/// Calculate total squared energy of signed integer samples.
///
/// All samples use the same unit; empty input gives zero.
#[must_use]
pub fn integer_signal_energy(samples: &[i32]) -> u128 {
    samples
        .iter()
        .map(|sample| u128::from(sample.unsigned_abs()).pow(2))
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn squares_negative_and_positive_samples() {
        assert_eq!(integer_signal_energy(&[-3, 4, 0]), 25);
    }

    #[test]
    fn handles_largest_signed_magnitude() {
        assert_eq!(integer_signal_energy(&[i32::MIN]), 1_u128 << 62);
    }
}
