//! Split whitespace-separated fields with double-quoted fragments and backslash escapes.

/// Split whitespace-separated fields with double-quoted fragments and backslash escapes.
///
/// Backslash quotes the next scalar anywhere; adjacent fragments join one field; unclosed quotes or dangling backslash are invalid.
#[must_use]
pub fn tokenize_quoted_fields(text: &str) -> Option<Vec<String>> {
    let mut tokens = Vec::new();
    let mut current = String::new();
    let (mut quoted, mut escaped, mut active) = (false, false, false);
    for ch in text.chars() {
        if escaped {
            current.push(ch);
            escaped = false;
            active = true;
        } else if ch == '\\' {
            escaped = true;
            active = true;
        } else if ch == '"' {
            quoted = !quoted;
            active = true;
        } else if ch.is_whitespace() && !quoted {
            if active {
                tokens.push(std::mem::take(&mut current));
                active = false;
            }
        } else {
            current.push(ch);
            active = true;
        }
    }
    if quoted || escaped {
        return None;
    }
    if active {
        tokens.push(current);
    }
    Some(tokens)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preserves_quoted_whitespace_and_empty_fields() {
        assert_eq!(
            tokenize_quoted_fields(r#"one "two three" "" four\ five"#),
            Some(vec![
                "one".to_owned(),
                "two three".to_owned(),
                String::new(),
                "four five".to_owned()
            ])
        );
    }

    #[test]
    fn rejects_incomplete_fields() {
        assert_eq!(
            [
                tokenize_quoted_fields("\"abc"),
                tokenize_quoted_fields("abc\\")
            ],
            [None, None]
        );
    }
}
