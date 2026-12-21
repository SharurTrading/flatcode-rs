//! Parse a complete double-quoted text value while borrowing ordinary unescaped content and owning only decoded content.

use std::borrow::Cow;

/// Invalid quoted text.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QuotedError {
    /// Outer double quotes are missing.
    MissingQuotes,
    /// A raw quote or ASCII control appears within the value.
    InvalidCharacter(usize),
    /// A backslash is not followed by a supported escape.
    InvalidEscape(usize),
}

/// Parse quoted text, retaining a borrowed view where decoding is unnecessary.
///
/// # Errors
/// Reports missing framing or the original byte position of malformed content.
pub fn quoted_text_value(input: &str) -> Result<Cow<'_, str>, QuotedError> {
    let body = input
        .strip_prefix('"')
        .and_then(|text| text.strip_suffix('"'))
        .ok_or(QuotedError::MissingQuotes)?;
    if !body.contains('\\') {
        if let Some((index, _)) = body
            .char_indices()
            .find(|(_, ch)| *ch == '"' || ch.is_ascii_control())
        {
            return Err(QuotedError::InvalidCharacter(index.saturating_add(1)));
        }
        return Ok(Cow::Borrowed(body));
    }
    let mut output = String::new();
    let mut chars = body.char_indices();
    while let Some((index, ch)) = chars.next() {
        match ch {
            '\\' => {
                let Some((_, escape)) = chars.next() else {
                    return Err(QuotedError::InvalidEscape(index.saturating_add(1)));
                };
                match escape {
                    '\\' => output.push('\\'),
                    '"' => output.push('"'),
                    'n' => output.push('\n'),
                    'r' => output.push('\r'),
                    't' => output.push('\t'),
                    _ => return Err(QuotedError::InvalidEscape(index.saturating_add(1))),
                }
            }
            '"' => return Err(QuotedError::InvalidCharacter(index.saturating_add(1))),
            control if control.is_ascii_control() => {
                return Err(QuotedError::InvalidCharacter(index.saturating_add(1)));
            }
            other => output.push(other),
        }
    }
    Ok(Cow::Owned(output))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn borrows_unescaped_unicode_content() {
        let text = String::from("\"a日b\"");
        let value = quoted_text_value(&text).expect("valid");
        let Cow::Borrowed(borrowed) = value else {
            panic!("expected borrowed value")
        };
        assert_eq!(borrowed, "a日b");
        assert!(std::ptr::eq(
            borrowed,
            std::ptr::from_ref(&text[1..text.len().saturating_sub(1)])
        ));
    }

    #[test]
    fn allocates_only_when_escape_decoding_is_required() {
        assert!(matches!(quoted_text_value(r#""\n""#), Ok(Cow::Owned(_))));
        assert_eq!(
            quoted_text_value(r#""a\n\t\"b""#),
            Ok(Cow::Owned(String::from("a\n\t\"b")))
        );
    }

    #[test]
    fn reports_original_byte_offsets_for_invalid_content() {
        assert_eq!(
            quoted_text_value(r#""é\x""#),
            Err(QuotedError::InvalidEscape(3))
        );
        assert_eq!(
            quoted_text_value(r#""a"b""#),
            Err(QuotedError::InvalidCharacter(2))
        );
        assert_eq!(quoted_text_value("abc"), Err(QuotedError::MissingQuotes));
    }
}
