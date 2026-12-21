//! Multiply two rectangular row-major integer matrices with checked dimensions and accumulation.

/// Matrix dimension, capacity or arithmetic failure.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MatrixError {
    /// Shapes do not match buffers or inner dimensions disagree.
    Shape,
    /// Output does not fit the cell budget or allocation.
    Budget,
    /// An accumulated value exceeds i128.
    Overflow,
}

/// Return a row-major product matrix with shape (left rows, right columns).
///
/// # Errors
/// Rejects incompatible dimensions, an excessive cell budget, or arithmetic overflow.
pub fn checked_matrix_product(
    left: &[i32],
    left_shape: (usize, usize),
    right: &[i32],
    right_shape: (usize, usize),
    max_cells: usize,
) -> Result<Vec<i128>, MatrixError> {
    let (rows, inner) = left_shape;
    let (right_rows, columns) = right_shape;
    if inner != right_rows
        || rows.checked_mul(inner) != Some(left.len())
        || inner.checked_mul(columns) != Some(right.len())
    {
        return Err(MatrixError::Shape);
    }
    let count = rows.checked_mul(columns).ok_or(MatrixError::Budget)?;
    if count > max_cells {
        return Err(MatrixError::Budget);
    }
    let mut output = Vec::new();
    output
        .try_reserve_exact(count)
        .map_err(|_| MatrixError::Budget)?;
    if count == 0 {
        return Ok(output);
    }
    for row in 0..rows {
        for column in 0..columns {
            let mut value = 0_i128;
            for shared in 0..inner {
                let a = row
                    .checked_mul(inner)
                    .and_then(|base| base.checked_add(shared))
                    .ok_or(MatrixError::Shape)?;
                let b = shared
                    .checked_mul(columns)
                    .and_then(|base| base.checked_add(column))
                    .ok_or(MatrixError::Shape)?;
                let product = i128::from(left[a])
                    .checked_mul(i128::from(right[b]))
                    .ok_or(MatrixError::Overflow)?;
                value = value.checked_add(product).ok_or(MatrixError::Overflow)?;
            }
            output.push(value);
        }
    }
    Ok(output)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn multiplies_rectangular_conforming_matrices() {
        assert_eq!(
            checked_matrix_product(&[1, 2, 3, 4, 5, 6], (2, 3), &[1, 2, 3, 4, 5, 6], (3, 2), 4),
            Ok(vec![22, 28, 49, 64])
        );
    }

    #[test]
    fn rejects_shape_and_output_budget() {
        assert_eq!(
            checked_matrix_product(&[1], (1, 1), &[2, 3], (2, 1), 1),
            Err(MatrixError::Shape)
        );
        assert_eq!(
            checked_matrix_product(&[1], (1, 1), &[2], (1, 1), 0),
            Err(MatrixError::Budget)
        );
    }

    #[test]
    fn supports_zero_inner_dimension() {
        assert_eq!(
            checked_matrix_product(&[], (2, 0), &[], (0, 3), 6),
            Ok(vec![0; 6])
        );
    }
}
