//! Normalize CRLF, bare CR and LF line terminators to a single LF convention.

/// Normalize CRLF, bare CR and LF line terminators to a single LF convention.
///
/// Preserves all nonterminator characters and the number of logical terminators.
#[must_use]
pub fn normalize_newlines(text: &str) -> String {
    let mut output = String::new();
    let mut chars = text.chars().peekable();
    while let Some(ch) = chars.next() {
        if ch == '\r' {
            if chars.peek() == Some(&'\n') {
                chars.next();
            }
            output.push('\n');
        } else {
            output.push(ch);
        }
    }
    output
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_mixed_line_endings() {
        assert_eq!(normalize_newlines("a\r\nb\rc\n"), "a\nb\nc\n");
    }

    #[test]
    fn does_not_change_unterminated_text() {
        assert_eq!(normalize_newlines("é日"), "é日");
    }
}
