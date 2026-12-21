//! Escape a single reference token using JSON Pointer tilde and slash encoding.

/// Escape a single reference token using JSON Pointer tilde and slash encoding.
///
/// All other Unicode characters are retained.
#[must_use]
pub fn encode_json_pointer_token(token: &str) -> String {
    let mut output = String::new();
    for ch in token.chars() {
        match ch {
            '~' => output.push_str("~0"),
            '/' => output.push_str("~1"),
            _ => output.push(ch),
        }
    }
    output
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapes_both_reserved_characters() {
        assert_eq!(encode_json_pointer_token("x/~0"), "x~1~00");
    }

    #[test]
    fn preserves_unicode_and_empty_token() {
        assert_eq!(
            [
                encode_json_pointer_token("é"),
                encode_json_pointer_token("")
            ],
            ["é".to_owned(), String::new()]
        );
    }
}
