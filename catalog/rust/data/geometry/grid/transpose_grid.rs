//! Transpose a rectangular row-major matrix into another row-major matrix.

/// Transpose a rectangular row-major matrix into another row-major matrix.
///
/// Input length must exactly match dimensions; output has swapped rows and columns.
#[must_use]
pub fn transpose_grid<T: Copy>(cells: &[T], rows: usize, columns: usize) -> Option<Vec<T>> {
    if rows.checked_mul(columns)? != cells.len() {
        return None;
    }
    if cells.is_empty() {
        return Some(Vec::new());
    }
    let mut output = Vec::with_capacity(cells.len());
    for column in 0..columns {
        output.extend(cells.iter().skip(column).step_by(columns).copied());
    }
    Some(output)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn transposes_rectangular_matrix() {
        assert_eq!(
            transpose_grid(&[1, 2, 3, 4, 5, 6], 2, 3),
            Some(vec![1, 4, 2, 5, 3, 6])
        );
    }

    #[test]
    fn validates_shape_before_transposing() {
        assert_eq!(
            [
                transpose_grid(&[1], 0, 1),
                transpose_grid(&[], 0, usize::MAX)
            ],
            [None, Some(vec![])]
        );
    }
}
