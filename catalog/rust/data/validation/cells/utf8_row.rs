//! Validates every cell of a byte record before exposing text.

/// Invalid UTF-8 in a logical row.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Utf8CellError {
    /// Zero-based column index.
    pub column: usize,
    /// Byte position of the invalid or incomplete sequence.
    pub offset: usize,
}

/// Converts a byte row to borrowed UTF-8 fields, collecting every invalid field.
///
/// # Errors
///
/// Returns all invalid column indexes and byte offsets, in column order.
pub fn utf8_row(fields: &[Vec<u8>]) -> Result<Vec<&str>, Vec<Utf8CellError>> {
    let mut values = Vec::new();
    let mut errors = Vec::new();
    for (column, bytes) in fields.iter().enumerate() {
        match std::str::from_utf8(bytes) {
            Ok(value) => values.push(value),
            Err(error) => errors.push(Utf8CellError {
                column,
                offset: error.valid_up_to(),
            }),
        }
    }
    if errors.is_empty() {
        Ok(values)
    } else {
        Err(errors)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_valid_utf8_including_empty_fields_and_rows() {
        assert_eq!(
            utf8_row(&[b"hi".to_vec(), "é".as_bytes().to_vec(), vec![]]),
            Ok(vec!["hi", "é", ""])
        );
        assert_eq!(utf8_row(&[]), Ok(vec![]));
    }

    #[test]
    fn reports_each_invalid_cell_and_byte_offset() {
        assert_eq!(
            utf8_row(&[vec![255], b"ok".to_vec(), vec![b'a', 0xc3]]),
            Err(vec![
                Utf8CellError {
                    column: 0,
                    offset: 0
                },
                Utf8CellError {
                    column: 2,
                    offset: 1
                },
            ])
        );
    }
}
