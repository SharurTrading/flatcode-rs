//! Convert byte-valued straight-alpha colors to premultiplied alpha using nearest integer rounding.

/// Convert byte-valued straight-alpha colors to premultiplied alpha using nearest integer rounding.
///
/// Alpha is preserved; RGB channels are in their existing color space.
// The weighted byte channels plus rounding bias fit u16 and the result is in 0..=255.
#[allow(clippy::arithmetic_side_effects, clippy::cast_possible_truncation)]
#[must_use]
pub fn premultiply_rgba(pixel: [u8; 4]) -> [u8; 4] {
    let alpha = u16::from(pixel[3]);
    let channel = |value: u8| ((u16::from(value) * alpha + 127) / 255) as u8;
    [
        channel(pixel[0]),
        channel(pixel[1]),
        channel(pixel[2]),
        pixel[3],
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preserves_alpha_and_scales_color() {
        assert_eq!(premultiply_rgba([255, 128, 32, 128]), [128, 64, 16, 128]);
    }

    #[test]
    fn clears_rgb_for_zero_alpha() {
        assert_eq!(premultiply_rgba([255, 255, 255, 0]), [0, 0, 0, 0]);
    }
}
