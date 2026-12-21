//! Locate the positive-height row containing a vertical coordinate.

/// Locate the positive-height row containing a vertical coordinate.
///
/// Offsets must be ascending, begin at zero and include a sentinel end. Zero-height rows contain no positions.
#[must_use]
pub fn row_at_height(offsets: &[u128], position: u128) -> Option<usize> {
    if offsets.first() != Some(&0) || !offsets.is_sorted() || position >= *offsets.last()? {
        return None;
    }
    offsets
        .partition_point(|&boundary| boundary <= position)
        .checked_sub(1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn skips_zero_height_rows() {
        assert_eq!(row_at_height(&[0, 4, 4, 7], 4), Some(2));
    }

    #[test]
    fn rejects_outside_extent_and_bad_offsets() {
        assert_eq!(
            [row_at_height(&[0, 4], 4), row_at_height(&[0, 3, 2], 1)],
            [None, None]
        );
    }
}
