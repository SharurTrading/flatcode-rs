//! Find the palette entry with the smallest squared RGB distance.

/// Find the palette entry with the smallest squared RGB distance.
///
/// Distance is computed in the given byte color space; earlier palette entry wins ties.
#[must_use]
pub fn rgb_palette_nearest(pixel: [u8; 3], palette: &[[u8; 3]]) -> Option<usize> {
    palette
        .iter()
        .enumerate()
        .min_by_key(|(_, color)| {
            pixel
                .iter()
                .zip(color.iter())
                .map(|(&a, &b)| u32::from(a.abs_diff(b)).pow(2))
                .sum::<u32>()
        })
        .map(|(index, _)| index)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chooses_smallest_squared_distance() {
        assert_eq!(
            rgb_palette_nearest([220, 10, 10], &[[0, 0, 0], [255, 0, 0], [0, 0, 255]]),
            Some(1)
        );
    }

    #[test]
    fn uses_first_equal_distance_and_handles_empty_palette() {
        assert_eq!(
            [
                rgb_palette_nearest([1, 0, 0], &[[0, 0, 0], [2, 0, 0]]),
                rgb_palette_nearest([1, 0, 0], &[])
            ],
            [Some(0), None]
        );
    }
}
