//! Resample a raster by mapping each destination coordinate to its source cell.

/// Resample a raster by mapping each destination coordinate to its source cell.
///
/// Both source dimensions must be positive; destination dimensions may be zero; mapping uses floor of scaled coordinates.
// Destination dimensions are nonzero after the empty case; products of host-sized indexes fit u128.
#[allow(clippy::arithmetic_side_effects)]
#[must_use]
pub fn nearest_neighbor_resample<T: Copy>(
    pixels: &[T],
    source: (usize, usize),
    destination: (usize, usize),
    max_pixels: usize,
) -> Option<Vec<T>> {
    let (sw, sh) = source;
    let (dw, dh) = destination;
    if sw == 0 || sh == 0 || pixels.len() != sw.checked_mul(sh)? {
        return None;
    }
    let count = dw.checked_mul(dh)?;
    if count > max_pixels {
        return None;
    }
    if count == 0 {
        return Some(Vec::new());
    }
    let mut output = Vec::new();
    output.try_reserve_exact(count).ok()?;
    for y in 0..dh {
        let sy = usize::try_from(y as u128 * sh as u128 / dh as u128).ok()?;
        for x in 0..dw {
            let sx = usize::try_from(x as u128 * sw as u128 / dw as u128).ok()?;
            output.push(*pixels.get(sy.checked_mul(sw)?.checked_add(sx)?)?);
        }
    }
    Some(output)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preserves_categorical_samples() {
        assert_eq!(
            nearest_neighbor_resample(&[1, 2, 3, 4], (2, 2), (4, 2), 8),
            Some(vec![1, 1, 2, 2, 3, 3, 4, 4])
        );
    }

    #[test]
    fn enforces_pixel_budget() {
        assert_eq!(nearest_neighbor_resample(&[1], (1, 1), (9, 9), 80), None);
    }
}
