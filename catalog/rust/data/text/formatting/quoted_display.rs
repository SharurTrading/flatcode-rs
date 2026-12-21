//! Format borrowed text in a validated double-quoted notation with explicit escapes for supported control characters.

use std::fmt::{self, Display};

/// First unsupported control character's original byte position.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct QuoteDisplayError(pub usize);

/// Validated borrowed text display.
pub struct QuotedDisplay<'a> {
    text: &'a str,
}

impl<'a> QuotedDisplay<'a> {
    /// Validate that every source scalar can be represented in the quoted syntax.
    ///
    /// # Errors
    /// Reports the original byte offset of an unsupported ASCII control character.
    pub fn new(text: &'a str) -> Result<Self, QuoteDisplayError> {
        if let Some((index, _)) = text
            .char_indices()
            .find(|(_, ch)| ch.is_ascii_control() && !matches!(ch, '\n' | '\r' | '\t'))
        {
            return Err(QuoteDisplayError(index));
        }
        Ok(Self { text })
    }
}

impl Display for QuotedDisplay<'_> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        use fmt::Write;
        f.write_char('"')?;
        for ch in self.text.chars() {
            match ch {
                '\\' => f.write_str("\\\\")?,
                '"' => {
                    f.write_char('\\')?;
                    f.write_char('"')?;
                }
                '\n' => f.write_str("\\n")?,
                '\r' => f.write_str("\\r")?,
                '\t' => f.write_str("\\t")?,
                other => f.write_char(other)?,
            }
        }
        f.write_char('"')
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quotes_and_escapes_supported_fragments() {
        let value = QuotedDisplay::new("a\n\"b\\").expect("valid");
        assert_eq!(value.to_string(), r#""a\n\"b\\""#);
    }

    #[test]
    fn rejects_unsupported_control_before_formatting() {
        assert_eq!(
            QuotedDisplay::new("é\u{0}").err(),
            Some(QuoteDisplayError(2))
        );
    }
}
