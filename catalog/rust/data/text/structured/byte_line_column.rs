//! Map a valid UTF-8 byte offset to a zero-based line and Unicode scalar column.

/// Map a valid UTF-8 byte offset to a zero-based line and Unicode scalar column.
///
/// LF terminates a line; CR counts as a scalar; offsets must be UTF-8 boundaries.
#[must_use]
pub fn byte_line_column(text: &str, offset: usize) -> Option<(usize, usize)> {
    let prefix = text.get(..offset)?;
    let line = prefix.bytes().filter(|&byte| byte == b'\n').count();
    let column = prefix.rsplit('\n').next()?.chars().count();
    Some((line, column))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_unicode_scalars_after_last_newline() {
        assert_eq!(byte_line_column("ø\néx", 5), Some((1, 1)));
    }

    #[test]
    fn rejects_inside_scalar_and_out_of_bounds() {
        assert_eq!(
            [byte_line_column("é", 1), byte_line_column("é", 3)],
            [None, None]
        );
    }
}
