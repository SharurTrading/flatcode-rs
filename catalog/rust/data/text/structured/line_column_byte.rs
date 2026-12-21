//! Map a zero-based line and Unicode scalar column to a UTF-8 byte offset.

/// Map a zero-based line and Unicode scalar column to a UTF-8 byte offset.
///
/// LF terminates lines; the end-of-line column is valid; CR counts as a scalar.
#[must_use]
pub fn line_column_byte(text: &str, line: usize, column: usize) -> Option<usize> {
    let mut start = 0_usize;
    for (index, segment) in text.split('\n').enumerate() {
        if index == line {
            let offset = segment
                .char_indices()
                .map(|(index, _)| index)
                .chain(std::iter::once(segment.len()))
                .nth(column)?;
            return start.checked_add(offset);
        }
        start = start.checked_add(segment.len())?.checked_add(1)?;
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_utf8_boundary_in_second_line() {
        assert_eq!(line_column_byte("a\néz", 1, 1), Some(4));
    }

    #[test]
    fn allows_trailing_empty_line() {
        assert_eq!(line_column_byte("a\n", 1, 0), Some(2));
    }

    #[test]
    fn rejects_out_of_range_coordinate() {
        assert_eq!(
            [line_column_byte("a", 0, 2), line_column_byte("a", 1, 0)],
            [None, None]
        );
    }
}
