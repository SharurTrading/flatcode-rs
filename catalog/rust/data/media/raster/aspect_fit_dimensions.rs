//! Calculate the largest integral raster dimensions fitting a bounding rectangle while approximating the source aspect ratio.

/// Calculate the largest integral raster dimensions fitting a bounding rectangle while approximating the source aspect ratio.
///
/// Source dimensions must be positive; the scaled dimension is floored, and bounds may be zero.
// Validated source dimensions are nonzero and two u32 lengths multiply within u64.
#[allow(clippy::arithmetic_side_effects)]
#[must_use]
pub fn aspect_fit_dimensions(source: (u32, u32), bounds: (u32, u32)) -> Option<(u32, u32)> {
    let (sw, sh) = (u64::from(source.0), u64::from(source.1));
    let (bw, bh) = (u64::from(bounds.0), u64::from(bounds.1));
    if sw == 0 || sh == 0 {
        return None;
    }
    let (width, height) = if bw * sh <= bh * sw {
        (bw, bw * sh / sw)
    } else {
        (bh * sw / sh, bh)
    };
    Some((u32::try_from(width).ok()?, u32::try_from(height).ok()?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fits_wide_and_tall_sources() {
        assert_eq!(
            [
                aspect_fit_dimensions((400, 200), (100, 100)),
                aspect_fit_dimensions((200, 400), (100, 100))
            ],
            [Some((100, 50)), Some((50, 100))]
        );
    }

    #[test]
    fn rejects_zero_source_dimension() {
        assert_eq!(aspect_fit_dimensions((0, 200), (100, 100)), None);
    }
}
