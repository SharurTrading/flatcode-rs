//! Convert row and column coordinates to an addressable row-major index.

/// Convert row and column coordinates to an addressable row-major index.
///
/// Coordinates are zero-based and bounds are exclusive.
#[must_use]
pub fn grid_index(
    row: usize,
    column: usize,
    width: std::num::NonZeroUsize,
    height: usize,
) -> Option<usize> {
    if row >= height || column >= width.get() {
        return None;
    }
    row.checked_mul(width.get())?.checked_add(column)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_row_major_coordinates() {
        assert_eq!(
            grid_index(2, 3, std::num::NonZeroUsize::new(5).expect("positive"), 4),
            Some(13)
        );
    }

    #[test]
    fn rejects_out_of_bounds_and_overflow() {
        assert_eq!(
            [
                grid_index(0, 3, std::num::NonZeroUsize::new(3).expect("positive"), 1),
                grid_index(2, 0, std::num::NonZeroUsize::MAX, 3)
            ],
            [None, None]
        );
    }
}
