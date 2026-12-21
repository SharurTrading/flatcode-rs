//! Decode one JSON Pointer reference token according to its two tilde escapes.

/// Decode one JSON Pointer reference token according to its two tilde escapes.
///
/// Only ~0 and ~1 are escapes. Raw slashes separate tokens and are invalid inside one token.
#[must_use]
pub fn decode_json_pointer_token(encoded: &str) -> Option<String> {
    let mut output = String::new();
    let mut chars = encoded.chars();
    while let Some(ch) = chars.next() {
        if ch == '/' {
            return None;
        }
        if ch == '~' {
            match chars.next()? {
                '0' => output.push('~'),
                '1' => output.push('/'),
                _ => return None,
            }
        } else {
            output.push(ch);
        }
    }
    Some(output)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_escapes_without_recursion() {
        assert_eq!(decode_json_pointer_token("~01~1"), Some("~1/".to_owned()));
    }

    #[test]
    fn only_an_escaped_slash_can_belong_to_a_token() {
        assert_eq!(decode_json_pointer_token("a/b"), None);
        assert_eq!(decode_json_pointer_token("a~1b").as_deref(), Some("a/b"));
    }

    #[test]
    fn rejects_invalid_escapes() {
        assert_eq!(
            [
                decode_json_pointer_token("abc~"),
                decode_json_pointer_token("~2")
            ],
            [None, None]
        );
    }
}
