//! Rotate a rectangular row-major grid clockwise by a quarter turn.

/// Rotate a rectangular row-major grid clockwise by a quarter turn.
///
/// Input length must equal rows times columns; output has swapped dimensions.
#[must_use]
pub fn rotate_grid_clockwise<T: Copy>(cells: &[T], rows: usize, columns: usize) -> Option<Vec<T>> {
    if rows.checked_mul(columns)? != cells.len() {
        return None;
    }
    if cells.is_empty() {
        return Some(Vec::new());
    }
    let mut output = Vec::with_capacity(cells.len());
    for column in 0..columns {
        for row in (0..rows).rev() {
            output.push(*cells.get(row.checked_mul(columns)?.checked_add(column)?)?);
        }
    }
    Some(output)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rotates_nonsquare_grid() {
        assert_eq!(
            rotate_grid_clockwise(&[1, 2, 3, 4, 5, 6], 2, 3),
            Some(vec![4, 1, 5, 2, 6, 3])
        );
    }

    #[test]
    fn rejects_incomplete_grid() {
        assert_eq!(rotate_grid_clockwise(&[1, 2, 3], 2, 2), None);
    }
}
