//! Copy a rectangular crop from a flat row-major raster.

/// Copy a rectangular crop from a flat row-major raster.
///
/// Crop is (x, y, width, height); both source shape and crop bounds must be valid.
#[must_use]
pub fn crop_raster<T: Copy>(
    pixels: &[T],
    width: usize,
    height: usize,
    crop: (usize, usize, usize, usize),
) -> Option<Vec<T>> {
    if width.checked_mul(height)? != pixels.len() {
        return None;
    }
    let (x, y, crop_width, crop_height) = crop;
    let right = x.checked_add(crop_width)?;
    let bottom = y.checked_add(crop_height)?;
    if right > width || bottom > height {
        return None;
    }
    let length = crop_width.checked_mul(crop_height)?;
    if length == 0 {
        return Some(Vec::new());
    }
    let mut cropped = Vec::new();
    cropped.try_reserve_exact(length).ok()?;
    for row in y..bottom {
        let start = row.checked_mul(width)?.checked_add(x)?;
        let end = start.checked_add(crop_width)?;
        cropped.extend_from_slice(pixels.get(start..end)?);
    }
    Some(cropped)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_rectangular_rows() {
        assert_eq!(
            crop_raster(&[1, 2, 3, 4, 5, 6], 3, 2, (1, 0, 2, 2)),
            Some(vec![2, 3, 5, 6])
        );
    }

    #[test]
    fn rejects_invalid_source_or_crop_shape() {
        assert_eq!(
            [
                crop_raster(&[1], 2, 2, (0, 0, 1, 1)),
                crop_raster(&[1], 1, 1, (1, 1, 1, 1))
            ],
            [None, None]
        );
    }
}
