//! Count occurrences of each possible intensity in a byte-valued raster.

/// Count occurrences of each possible intensity in a byte-valued raster.
///
/// Each input byte represents one scalar intensity; all 256 bins remain present.
#[must_use]
pub fn raster_histogram_u8(pixels: &[u8]) -> [u64; 256] {
    let mut histogram = [0_u64; 256];
    for &pixel in pixels {
        let count = &mut histogram[usize::from(pixel)];
        *count = count.saturating_add(1);
    }
    histogram
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_extreme_and_repeated_intensities() {
        assert_eq!(
            {
                let bins = raster_histogram_u8(&[0, 255, 0, 7]);
                (bins[0], bins[255], bins[7], bins[1])
            },
            (2, 1, 1, 0)
        );
    }

    #[test]
    fn retains_zero_count_bins() {
        assert_eq!(raster_histogram_u8(&[]), [0_u64; 256]);
    }
}
