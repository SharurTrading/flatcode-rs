//! Flatten ragged rows into a single value buffer and row offsets.

/// Flatten ragged rows into a single value buffer and row offsets.
///
/// Offsets include a sentinel end position; equal neighboring offsets represent empty rows.
///
/// # Errors
/// Fails if the combined rows or their offset table cannot fit in memory.
pub fn flatten_ragged_rows<T: Copy>(
    rows: &[&[T]],
) -> Result<(Vec<T>, Vec<usize>), std::collections::TryReserveError> {
    let mut data = Vec::new();
    let mut offsets = vec![0];
    offsets.try_reserve_exact(rows.len())?;
    for row in rows {
        data.try_reserve(row.len())?;
        data.extend_from_slice(row);
        offsets.push(data.len());
    }
    Ok((data, offsets))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retains_empty_row_boundaries() {
        assert_eq!(
            flatten_ragged_rows(&[&[1, 2], &[], &[3]]).unwrap(),
            (vec![1, 2, 3], vec![0, 2, 2, 3])
        );
    }

    #[test]
    fn includes_empty_buffer_sentinel() {
        assert_eq!(flatten_ragged_rows::<u8>(&[]).unwrap(), (vec![], vec![0]));
    }

    #[test]
    fn rejects_unrepresentable_combined_length_even_for_zero_sized_values() {
        let row = [(); usize::MAX];
        assert!(flatten_ragged_rows(&[&row, &[()]]).is_err());
    }
}
