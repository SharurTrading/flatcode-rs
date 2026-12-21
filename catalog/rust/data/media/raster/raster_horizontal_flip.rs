//! Mirror a row-major rectangular raster across its vertical axis.

/// Mirror a row-major rectangular raster across its vertical axis.
///
/// Source length must match dimensions exactly.
#[must_use]
pub fn raster_horizontal_flip<T: Copy>(
    pixels: &[T],
    width: usize,
    height: usize,
) -> Option<Vec<T>> {
    if width.checked_mul(height)? != pixels.len() {
        return None;
    }
    if pixels.is_empty() {
        return Some(Vec::new());
    }
    Some(
        pixels
            .chunks_exact(width)
            .flat_map(|row| row.iter().rev())
            .copied()
            .collect(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reverses_each_row_independently() {
        assert_eq!(
            raster_horizontal_flip(&[1, 2, 3, 4, 5, 6], 3, 2),
            Some(vec![3, 2, 1, 6, 5, 4])
        );
    }

    #[test]
    fn rejects_invalid_shape() {
        assert_eq!(raster_horizontal_flip(&[1, 2], 1, 1), None);
    }
}
