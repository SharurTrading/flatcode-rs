//! Split a Unicode text record into fixed counts of Unicode scalar values.

/// Split a Unicode text record into fixed counts of Unicode scalar values.
///
/// Field widths count scalars rather than bytes or grapheme clusters; all fields must consume the record exactly.
#[must_use]
pub fn fixed_width_scalar_fields<'a>(row: &'a str, widths: &[usize]) -> Option<Vec<&'a str>> {
    let mut chars = row
        .char_indices()
        .map(|(offset, _)| offset)
        .chain(std::iter::once(row.len()));
    let mut start = chars.next()?;
    let mut fields = Vec::with_capacity(widths.len());
    for &width in widths {
        let mut end = start;
        for _ in 0..width {
            end = chars.next()?;
        }
        fields.push(row.get(start..end)?);
        start = end;
    }
    (start == row.len()).then_some(fields)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_multibyte_characters_as_single_scalars() {
        assert_eq!(
            fixed_width_scalar_fields("a日éz", &[2, 1, 1]),
            Some(vec!["a日", "é", "z"])
        );
    }

    #[test]
    fn requires_exact_scalar_count() {
        assert_eq!(
            [
                fixed_width_scalar_fields("日", &[2]),
                fixed_width_scalar_fields("日é", &[1])
            ],
            [None, None]
        );
    }
}
