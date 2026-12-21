//! Prefix every nonempty logical line while preserving line terminators.

/// Prefix every nonempty logical line while preserving line terminators.
///
/// LF and CRLF are supported; a bare CR remains ordinary data.
#[must_use]
pub fn indent_nonempty_lines(text: &str, indentation: &str) -> String {
    let mut result = String::new();
    for line in text.split_inclusive('\n') {
        if line != "\n" && line != "\r\n" {
            result.push_str(indentation);
        }
        result.push_str(line);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preserves_mixed_line_endings_and_empty_lines() {
        assert_eq!(
            indent_nonempty_lines("one\r\n\nlast", "  "),
            "  one\r\n\n  last"
        );
    }

    #[test]
    fn does_not_add_line_after_terminator() {
        assert_eq!(indent_nonempty_lines("x\n", "--"), "--x\n");
    }
}
