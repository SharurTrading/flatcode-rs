//! Canonicalize sparse coordinates into compressed sparse row buffers.

/// Canonicalize sparse coordinates into compressed sparse row buffers.
///
/// Rows and columns are validated; duplicate coordinate values are summed in widened arithmetic;
/// unrepresentable totals are rejected and zero totals are omitted. Returns `None` if the row-offset
/// allocation cannot be reserved.
#[must_use]
pub fn sparse_to_csr(
    rows: usize,
    columns: usize,
    entries: &[(usize, usize, i64)],
) -> Option<(Vec<usize>, Vec<usize>, Vec<i64>)> {
    let mut grouped: std::collections::BTreeMap<(usize, usize), i128> =
        std::collections::BTreeMap::new();
    for &(row, column, value) in entries {
        if row >= rows || column >= columns {
            return None;
        }
        let total = grouped.entry((row, column)).or_default();
        *total = total.checked_add(i128::from(value))?;
    }
    let offset_count = rows.checked_add(1)?;
    let mut row_offsets = Vec::new();
    row_offsets.try_reserve_exact(offset_count).ok()?;
    row_offsets.resize(offset_count, 0_usize);
    let mut column_indices = Vec::new();
    let mut values = Vec::new();
    for ((row, column), value) in grouped {
        if value == 0 {
            continue;
        }
        let value = i64::try_from(value).ok()?;
        let count = row_offsets.get_mut(row.checked_add(1)?)?;
        *count = count.checked_add(1)?;
        column_indices.push(column);
        values.push(value);
    }
    for row in 1..row_offsets.len() {
        row_offsets[row] = row_offsets[row].checked_add(row_offsets[row.checked_sub(1)?])?;
    }
    Some((row_offsets, column_indices, values))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn canonicalizes_unsorted_duplicates_and_empty_rows() {
        assert_eq!(
            sparse_to_csr(3, 4, &[(2, 1, 5), (0, 3, 4), (0, 3, -1), (2, 0, 2)]),
            Some((vec![0, 1, 1, 3], vec![3, 0, 1], vec![3, 2, 5]))
        );
    }

    #[test]
    fn rejects_duplicate_sum_overflow() {
        assert_eq!(sparse_to_csr(1, 1, &[(0, 0, i64::MAX), (0, 0, 1)]), None);
    }

    #[test]
    fn duplicate_total_is_independent_of_input_order() {
        assert_eq!(
            sparse_to_csr(1, 1, &[(0, 0, i64::MAX), (0, 0, 1), (0, 0, -1)]),
            Some((vec![0, 1], vec![0], vec![i64::MAX]))
        );
        assert_eq!(
            sparse_to_csr(1, 1, &[(0, 0, -1), (0, 0, i64::MAX), (0, 0, 1)]),
            Some((vec![0, 1], vec![0], vec![i64::MAX]))
        );
    }

    #[test]
    fn rejects_unrepresentable_row_offset_capacity() {
        assert_eq!(sparse_to_csr(usize::MAX, 0, &[]), None);
        assert_eq!(sparse_to_csr(usize::MAX - 1, 0, &[]), None);
    }
}
