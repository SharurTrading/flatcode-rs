//! Compute rounded full-range BT.601-style integer luma from an RGB byte triple.

/// Compute rounded full-range BT.601-style integer luma from an RGB byte triple.
///
/// Uses weighted gamma-encoded RGB components 299:587:114, yielding one byte.
// Byte inputs and weights summing to 1000 bound the rounded result to 0..=255 and the intermediate to u32.
#[allow(clippy::arithmetic_side_effects, clippy::cast_possible_truncation)]
#[must_use]
pub fn rgb_luma_bt601(pixel: [u8; 3]) -> u8 {
    let weighted =
        u32::from(pixel[0]) * 299 + u32::from(pixel[1]) * 587 + u32::from(pixel[2]) * 114;
    ((weighted + 500) / 1000) as u8
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preserves_black_white_and_primary_weights() {
        assert_eq!(
            [
                [0, 0, 0],
                [255, 255, 255],
                [255, 0, 0],
                [0, 255, 0],
                [0, 0, 255]
            ]
            .map(rgb_luma_bt601),
            [0, 255, 76, 150, 29]
        );
    }

    #[test]
    fn preserves_gray_value() {
        assert_eq!(rgb_luma_bt601([37, 37, 37]), 37);
    }
}
