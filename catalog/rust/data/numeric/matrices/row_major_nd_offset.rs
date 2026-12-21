//! Compute the flattened row-major offset of an arbitrary-dimensional integer coordinate.

/// Compute the flattened row-major offset of an arbitrary-dimensional integer coordinate.
///
/// Coordinate count must equal shape rank; each coordinate is below its dimension; the total number
/// of cells must fit `usize`. Rank zero represents one scalar at offset zero.
#[must_use]
pub fn row_major_nd_offset(shape: &[usize], coordinates: &[usize]) -> Option<usize> {
    if shape.len() != coordinates.len() {
        return None;
    }
    shape
        .iter()
        .try_fold(1_usize, |size, &dimension| size.checked_mul(dimension))?;
    let mut offset = 0_usize;
    for (&dimension, &coordinate) in shape.iter().zip(coordinates) {
        if coordinate >= dimension {
            return None;
        }
        offset = offset.checked_mul(dimension)?.checked_add(coordinate)?;
    }
    Some(offset)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calculates_row_major_offset_for_three_dimensions() {
        assert_eq!(row_major_nd_offset(&[2, 3, 4], &[1, 2, 3]), Some(23));
    }

    #[test]
    fn rejects_mismatched_or_outside_coordinates() {
        assert_eq!(
            [
                row_major_nd_offset(&[2, 3], &[1]),
                row_major_nd_offset(&[2], &[2])
            ],
            [None, None]
        );
    }

    #[test]
    fn rejects_unrepresentable_shape_and_handles_scalar() {
        assert_eq!(row_major_nd_offset(&[usize::MAX, 2], &[0, 0]), None);
        assert_eq!(row_major_nd_offset(&[], &[]), Some(0));
    }
}
