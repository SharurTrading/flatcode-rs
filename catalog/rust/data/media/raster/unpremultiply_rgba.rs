//! Recover approximate straight-alpha color from a validated premultiplied byte pixel.

/// Recover approximate straight-alpha color from a validated premultiplied byte pixel.
///
/// RGB channels must not exceed alpha; transparent black maps to transparent black.
// The alpha is positive and validated colors do not exceed alpha; intermediate products fit u16.
#[allow(clippy::arithmetic_side_effects)]
#[must_use]
pub fn unpremultiply_rgba(pixel: [u8; 4]) -> Option<[u8; 4]> {
    let alpha = u16::from(pixel[3]);
    if pixel[..3].iter().any(|&value| u16::from(value) > alpha) {
        return None;
    }
    if alpha == 0 {
        return Some([0; 4]);
    }
    let channel = |value: u8| u8::try_from((u16::from(value) * 255 + alpha / 2) / alpha).ok();
    Some([
        channel(pixel[0])?,
        channel(pixel[1])?,
        channel(pixel[2])?,
        pixel[3],
    ])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recovers_endpoint_and_midpoint_colors() {
        assert_eq!(
            unpremultiply_rgba([128, 64, 0, 128]),
            Some([255, 128, 0, 128])
        );
    }

    #[test]
    fn rejects_nonpremultiplied_color() {
        assert_eq!(unpremultiply_rgba([200, 0, 0, 100]), None);
    }
}
