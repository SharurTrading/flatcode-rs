//! Apply nonoverlapping replacements indexed in the original sequence.

/// Apply nonoverlapping replacements indexed in the original sequence.
///
/// Edit ranges must be ascending and within original; empty ranges insert; order of equal-position insertions is preserved.
#[must_use]
pub fn sorted_byte_patch<T: Copy>(
    original: &[T],
    edits: &[(std::ops::Range<usize>, &[T])],
) -> Option<Vec<T>> {
    let mut removed = 0_usize;
    let mut inserted = 0_usize;
    let mut prior_end = 0;
    for (range, replacement) in edits {
        if range.start < prior_end || range.end > original.len() || range.start > range.end {
            return None;
        }
        removed = removed.checked_add(range.len())?;
        inserted = inserted.checked_add(replacement.len())?;
        prior_end = range.end;
    }
    let final_len = original.len().checked_sub(removed)?.checked_add(inserted)?;
    let mut output = Vec::new();
    output.try_reserve_exact(final_len).ok()?;
    let mut cursor = 0;
    for (range, replacement) in edits {
        output.extend_from_slice(original.get(cursor..range.start)?);
        output.extend_from_slice(replacement);
        cursor = range.end;
    }
    output.extend_from_slice(original.get(cursor..)?);
    Some(output)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uses_original_coordinates_for_all_edits() {
        assert_eq!(
            sorted_byte_patch(b"abcdef", &[(1..3, b"X"), (4..4, b"YZ")]),
            Some(b"aXdYZef".to_vec())
        );
    }

    #[test]
    fn valid_final_length_does_not_depend_on_intermediate_length() {
        let original = vec![(); usize::MAX];
        let output = sorted_byte_patch(&original, &[(0..0, &[()]), (0..usize::MAX, &[])]);
        assert_eq!(output, Some(vec![()]));
    }

    #[test]
    fn rejects_overlapping_edits() {
        assert_eq!(
            sorted_byte_patch(b"abcd", &[(0..2, b"X"), (1..3, b"Y")]),
            None
        );
    }
}
