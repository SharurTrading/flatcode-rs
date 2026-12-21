//! Multiply a sparse coordinate matrix by a dense vector.

/// Multiply a sparse coordinate matrix by a dense vector.
///
/// Entries may be unordered; repeated coordinates are additive; all indexes and dimensions must be valid.
/// Returns `None` if the output allocation cannot be reserved.
#[must_use]
pub fn sparse_matrix_vector(
    rows: usize,
    columns: usize,
    entries: &[(usize, usize, i32)],
    vector: &[i32],
) -> Option<Vec<i128>> {
    if vector.len() != columns
        || entries
            .iter()
            .any(|&(row, column, _)| row >= rows || column >= columns)
    {
        return None;
    }
    let mut result = Vec::new();
    result.try_reserve_exact(rows).ok()?;
    result.resize(rows, 0_i128);
    for &(row, column, coefficient) in entries {
        let product = i128::from(coefficient).checked_mul(i128::from(*vector.get(column)?))?;
        let sum = result.get_mut(row)?;
        *sum = sum.checked_add(product)?;
    }
    Some(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adds_duplicate_entries_and_keeps_empty_rows() {
        assert_eq!(
            sparse_matrix_vector(3, 2, &[(0, 1, 2), (0, 1, 3), (2, 0, -1)], &[4, 5]),
            Some(vec![25, 0, -4])
        );
    }

    #[test]
    fn rejects_invalid_coordinate() {
        assert_eq!(sparse_matrix_vector(1, 1, &[(1, 0, 5)], &[1]), None);
    }

    #[test]
    fn rejects_unrepresentable_output_capacity() {
        assert_eq!(sparse_matrix_vector(usize::MAX, 0, &[], &[]), None);
    }
}
