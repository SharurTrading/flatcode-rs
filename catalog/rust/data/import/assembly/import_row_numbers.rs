//! Original import record coordinates across chunks.

/// The batch contains an unrepresentable logical record number.
#[derive(Debug, PartialEq, Eq)]
pub struct NumberOverflow;
/// Numbers all rows beginning with the supplied logical number.
///
/// # Errors
/// Reports overflow if any row's logical number cannot be represented.
pub fn import_row_numbers<T>(start: u64, rows: &[T]) -> Result<Vec<(u64, &T)>, NumberOverflow> {
    rows.iter()
        .enumerate()
        .map(|(offset, row)| {
            let number = start
                .checked_add(u64::try_from(offset).map_err(|_| NumberOverflow)?)
                .ok_or(NumberOverflow)?;
            Ok((number, row))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn includes_blank_rows_in_numbering() {
        assert_eq!(
            import_row_numbers(8, &["a", "", "b"]),
            Ok(vec![(8, &"a"), (9, &""), (10, &"b")])
        );
    }

    #[test]
    fn accepts_last_representable_record() {
        assert_eq!(import_row_numbers(u64::MAX, &[1]), Ok(vec![(u64::MAX, &1)]));
    }

    #[test]
    fn rejects_unrepresentable_next_record() {
        assert_eq!(import_row_numbers(u64::MAX, &[1, 2]), Err(NumberOverflow));
    }
}
