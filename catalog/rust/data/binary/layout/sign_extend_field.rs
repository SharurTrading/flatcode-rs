//! Decode a value from an explicitly sized two's-complement field.

/// Decode a value from an explicitly sized two's-complement field.
///
/// Width is 1 through 64 and unused high bits must be zero.
// The validated width is in 1..=64, so the shift is in 0..=63.
#[allow(clippy::arithmetic_side_effects)]
#[must_use]
pub fn sign_extend_field(word: u64, width: u32) -> Option<i64> {
    if width == 0 || width > 64 || (width < 64 && word >> width != 0) {
        return None;
    }
    let shift = 64 - width;
    Some(i64::from_ne_bytes((word << shift).to_ne_bytes()) >> shift)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sign_extends_negative_field() {
        assert_eq!(
            [sign_extend_field(0b1110, 4), sign_extend_field(0b0110, 4)],
            [Some(-2), Some(6)]
        );
    }

    #[test]
    fn rejects_high_bits() {
        assert_eq!(sign_extend_field(16, 4), None);
    }

    #[test]
    fn accepts_full_width_signed_minimum() {
        assert_eq!(sign_extend_field(1_u64 << 63, 64), Some(i64::MIN));
    }
}
