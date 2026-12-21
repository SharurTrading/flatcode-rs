//! Split a fixed-width byte record into exactly declared field lengths.

/// Split a fixed-width byte record into exactly declared field lengths.
///
/// Field widths may be zero; sum of widths must equal row byte count.
#[must_use]
pub fn fixed_width_byte_fields<'a>(row: &'a [u8], widths: &[usize]) -> Option<Vec<&'a [u8]>> {
    let mut offset = 0_usize;
    let mut fields = Vec::with_capacity(widths.len());
    for &width in widths {
        let end = offset.checked_add(width)?;
        fields.push(row.get(offset..end)?);
        offset = end;
    }
    (offset == row.len()).then_some(fields)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preserves_exact_field_boundaries_and_empty_fields() {
        assert_eq!(
            fixed_width_byte_fields(b"abcdef", &[2, 0, 4]),
            Some(vec![&b"ab"[..], &b""[..], &b"cdef"[..]])
        );
    }

    #[test]
    fn rejects_trailing_or_missing_record_bytes() {
        assert_eq!(
            [
                fixed_width_byte_fields(b"abc", &[1, 1]),
                fixed_width_byte_fields(b"abc", &[4])
            ],
            [None, None]
        );
    }
}
