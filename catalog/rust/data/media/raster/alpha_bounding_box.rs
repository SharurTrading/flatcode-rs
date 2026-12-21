//! Find the half-open bounding rectangle of all nontransparent pixels.

/// Malformed raster dimensions.
#[derive(Debug, PartialEq, Eq)]
pub struct InvalidRaster;

/// Find the half-open bounding rectangle of all nontransparent pixels.
///
/// A malformed shape is an error; absence of visible pixels returns None.
///
/// # Errors
/// Returns an error when dimensions do not match pixel count.
// Nonempty rectangular shape guarantees positive width and bounds remain within its dimensions.
#[allow(clippy::arithmetic_side_effects)]
pub fn alpha_bounding_box(
    pixels: &[[u8; 4]],
    width: usize,
    height: usize,
) -> Result<Option<(usize, usize, usize, usize)>, InvalidRaster> {
    if width.checked_mul(height) != Some(pixels.len()) {
        return Err(InvalidRaster);
    }
    if pixels.is_empty() {
        return Ok(None);
    }
    let mut bounds: Option<(usize, usize, usize, usize)> = None;
    for (index, pixel) in pixels.iter().enumerate() {
        if pixel[3] == 0 {
            continue;
        }
        let x = index % width;
        let y = index / width;
        bounds = Some(match bounds {
            None => (x, y, x + 1, y + 1),
            Some((left, top, right, bottom)) => {
                (left.min(x), top.min(y), right.max(x + 1), bottom.max(y + 1))
            }
        });
    }
    Ok(bounds)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encloses_nontransparent_cells() {
        assert_eq!(
            alpha_bounding_box(
                &[[0; 4], [0, 0, 0, 2], [0; 4], [0; 4], [0; 4], [0, 0, 0, 255]],
                3,
                2
            ),
            Ok(Some((1, 0, 3, 2)))
        );
    }

    #[test]
    fn distinguishes_fully_transparent_from_malformed() {
        assert_eq!(
            [
                alpha_bounding_box(&[[0; 4]], 1, 1),
                alpha_bounding_box(&[[0; 4]], 2, 1)
            ],
            [Ok(None), Err(InvalidRaster)]
        );
    }
}
