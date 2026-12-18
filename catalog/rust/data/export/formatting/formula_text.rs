//! Explicit apostrophe encoding of formula-like spreadsheet text cells.

use std::borrow::Cow;

/// Prefixes an apostrophe to text beginning with a formula marker, or with tab,
/// carriage return or line feed. Also checks for formula markers after ASCII
/// whitespace. Ordinary text is borrowed unchanged.
///
/// Use only for a spreadsheet import convention that interprets a leading
/// apostrophe as literal text. This deliberately changes exported cell bytes;
/// other consumers may display the apostrophe.
#[must_use]
pub fn formula_text(text: &str) -> Cow<'_, str> {
    let first = text.as_bytes().first().copied();
    let trimmed_first = text.trim_ascii_start().as_bytes().first().copied();
    if first.is_some_and(|byte| matches!(byte, b'\t' | b'\r' | b'\n'))
        || trimmed_first.is_some_and(|byte| matches!(byte, b'=' | b'+' | b'-' | b'@'))
    {
        Cow::Owned(format!("'{text}"))
    } else {
        Cow::Borrowed(text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prefixes_formula_like_text_with_an_apostrophe() {
        for text in ["=x", "+x", "-2", "@x", "  =x", "\ttext", "\rtext", "\ntext"] {
            assert_eq!(formula_text(text), format!("'{text}"));
        }
    }

    #[test]
    fn borrows_literal_text_without_modification() {
        for text in ["", "literal", "'=x", "abc=1", "  "] {
            assert!(matches!(formula_text(text), Cow::Borrowed(value) if value == text));
        }
    }
}
