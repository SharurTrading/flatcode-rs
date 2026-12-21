//! Borrow one diagonal from a square row-major matrix.

/// Borrow one diagonal from a square row-major matrix.
///
/// Offset zero is the main diagonal; positive offsets select upper diagonals and negative offsets lower diagonals; nonexistent offsets yield an empty diagonal.
#[must_use]
pub fn matrix_diagonal<T>(cells: &[T], side: usize, offset: i64) -> Option<Vec<&T>> {
    if side.checked_mul(side)? != cells.len() {
        return None;
    }
    let Ok(shift) = usize::try_from(offset.unsigned_abs()) else {
        return Some(Vec::new());
    };
    if shift >= side {
        return Some(Vec::new());
    }
    let count = side.checked_sub(shift)?;
    let (row_start, column_start) = if offset < 0 { (shift, 0) } else { (0, shift) };
    (0..count)
        .map(|index| {
            let row = row_start.checked_add(index)?;
            let column = column_start.checked_add(index)?;
            cells.get(row.checked_mul(side)?.checked_add(column)?)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selects_upper_and_lower_diagonals() {
        assert_eq!(
            [
                matrix_diagonal(&[1, 2, 3, 4], 2, 1),
                matrix_diagonal(&[1, 2, 3, 4], 2, -1)
            ],
            [Some(vec![&2]), Some(vec![&3])]
        );
    }

    #[test]
    fn rejects_non_square_buffer_and_accepts_missing_diagonal() {
        assert_eq!(
            [matrix_diagonal(&[1, 2], 2, 0), matrix_diagonal(&[1], 1, 2)],
            [None, Some(vec![])]
        );
    }

    #[test]
    fn returns_empty_for_extreme_offsets() {
        assert_eq!(matrix_diagonal(&[1], 1, i64::MIN), Some(vec![]));
        assert_eq!(matrix_diagonal(&[1], 1, i64::MAX), Some(vec![]));
    }
}
