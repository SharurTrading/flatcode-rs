//! Quantize a signed measurement to the nearest multiple of a positive step.

/// Quantize a signed measurement to the nearest multiple of a positive step.
///
/// Ties move away from zero; returns None if the rounded value exceeds i64.
// The divisor is nonzero, remainder is smaller, and result magnitude multiplication is checked.
#[allow(clippy::arithmetic_side_effects)]
#[must_use]
pub fn quantize_signal(value: i64, step: std::num::NonZeroU32) -> Option<i64> {
    let magnitude = value.unsigned_abs();
    let step = u64::from(step.get());
    let quotient = magnitude / step;
    let remainder = magnitude % step;
    let rounded = quotient
        .checked_add(u64::from(remainder >= step - remainder))?
        .checked_mul(step)?;
    let signed = i128::from(rounded) * if value < 0 { -1 } else { 1 };
    i64::try_from(signed).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rounds_ties_away_from_zero() {
        assert_eq!(
            [
                quantize_signal(5, std::num::NonZeroU32::new(2).expect("positive")),
                quantize_signal(-5, std::num::NonZeroU32::new(2).expect("positive"))
            ],
            [Some(6), Some(-6)]
        );
    }

    #[test]
    fn rejects_unrepresentable_rounded_value() {
        assert_eq!(
            quantize_signal(i64::MAX, std::num::NonZeroU32::new(2).expect("positive")),
            None
        );
    }
}
