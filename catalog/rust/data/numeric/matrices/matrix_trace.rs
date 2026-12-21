//! Sum the main diagonal of a square row-major matrix with widened arithmetic.

/// Sum the main diagonal of a square row-major matrix with widened arithmetic.
///
/// Source length must exactly match the square dimensions; empty square has trace zero.
#[must_use]
pub fn matrix_trace(cells: &[i64], side: usize) -> Option<i128> {
    if side.checked_mul(side)? != cells.len() {
        return None;
    }
    let mut sum = 0_i128;
    for index in 0..side {
        let position = index.checked_mul(side)?.checked_add(index)?;
        sum = sum.checked_add(i128::from(*cells.get(position)?))?;
    }
    Some(sum)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sums_diagonal_only() {
        assert_eq!(matrix_trace(&[1, 9, 8, 2], 2), Some(3));
    }

    #[test]
    fn handles_empty_and_bad_shape() {
        assert_eq!(
            [matrix_trace(&[], 0), matrix_trace(&[1], 2)],
            [Some(0), None]
        );
    }
}
