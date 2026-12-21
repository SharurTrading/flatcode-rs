//! Composite a straight-alpha RGBA pixel over an opaque RGB pixel using integer rounding.

/// Composite a straight-alpha RGBA pixel over an opaque RGB pixel using integer rounding.
///
/// Channels are byte-valued in the same color space; no gamma conversion is performed.
// The complementary alpha weights sum to 255, and the rounded channel is in 0..=255.
#[allow(clippy::arithmetic_side_effects, clippy::cast_possible_truncation)]
#[must_use]
pub fn rgba_over_opaque(foreground: [u8; 4], background: [u8; 3]) -> [u8; 3] {
    let alpha = u16::from(foreground[3]);
    std::array::from_fn(|index| {
        let weighted =
            u16::from(foreground[index]) * alpha + u16::from(background[index]) * (255 - alpha);
        ((weighted + 127) / 255) as u8
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preserves_transparent_and_opaque_endpoints() {
        assert_eq!(
            [
                rgba_over_opaque([255, 10, 20, 0], [0, 30, 40]),
                rgba_over_opaque([255, 10, 20, 255], [0, 30, 40])
            ],
            [[0, 30, 40], [255, 10, 20]]
        );
    }

    #[test]
    fn blends_intermediate_alpha() {
        assert_eq!(
            rgba_over_opaque([255, 0, 0, 128], [0, 0, 255]),
            [128, 0, 127]
        );
    }
}
