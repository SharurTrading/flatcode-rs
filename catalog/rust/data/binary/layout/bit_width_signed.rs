//! Determine the minimum two's-complement field width needed to encode a signed integer.

/// Determine the minimum two's-complement field width needed to encode a signed integer.
///
/// Returns at least one bit, including for zero and negative one.
// leading_zeros is in 0..=64, making 65 minus the count positive.
#[allow(clippy::arithmetic_side_effects)]
#[must_use]
pub fn bit_width_signed(value: i64) -> u32 {
    let magnitude_bits = if value < 0 {
        (!value).leading_zeros()
    } else {
        value.leading_zeros()
    };
    65 - magnitude_bits
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retains_sign_bit() {
        assert_eq!(
            [
                bit_width_signed(0),
                bit_width_signed(-1),
                bit_width_signed(7),
                bit_width_signed(-8)
            ],
            [1, 1, 4, 4]
        );
    }

    #[test]
    fn handles_signed_extremes() {
        assert_eq!(
            [bit_width_signed(i64::MIN), bit_width_signed(i64::MAX)],
            [64, 64]
        );
    }
}
