//! Check whether a square row-major matrix equals its transpose.

/// Check whether a square row-major matrix equals its transpose.
///
/// Source length must exactly match the square dimension.
#[must_use]
pub fn matrix_is_symmetric<T: Eq>(cells: &[T], side: usize) -> Option<bool> {
    if side.checked_mul(side)? != cells.len() {
        return None;
    }
    for row in 0..side {
        for column in row..side {
            let a = row.checked_mul(side)?.checked_add(column)?;
            let b = column.checked_mul(side)?.checked_add(row)?;
            if cells.get(a)? != cells.get(b)? {
                return Some(false);
            }
        }
    }
    Some(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recognizes_equal_offdiagonal_pairs() {
        assert_eq!(
            [
                matrix_is_symmetric(&[1, 2, 2, 3], 2),
                matrix_is_symmetric(&[1, 2, 4, 3], 2)
            ],
            [Some(true), Some(false)]
        );
    }

    #[test]
    fn rejects_malformed_square() {
        assert_eq!(matrix_is_symmetric(&[1, 2], 2), None);
    }
}
