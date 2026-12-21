//! Replace one validated UTF-8 byte span atomically after checking resulting size and allocation.

use std::ops::Range;

/// Text replacement failure.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextReplaceError {
    /// Span is inverted, outside input, or inside a UTF-8 scalar.
    Span,
    /// Result would exceed caller byte budget.
    Budget,
    /// Result size is unrepresentable or allocation failed.
    Capacity,
}

/// Validate the replacement before changing any text.
///
/// # Errors
/// Reports invalid span, exceeded budget and storage failure separately.
pub fn checked_text_replace(
    text: &mut String,
    span: Range<usize>,
    replacement: &str,
    max_bytes: usize,
) -> Result<(), TextReplaceError> {
    if text.get(span.clone()).is_none() {
        return Err(TextReplaceError::Span);
    }
    let length = text
        .len()
        .checked_sub(span.len())
        .and_then(|length| length.checked_add(replacement.len()))
        .ok_or(TextReplaceError::Capacity)?;
    if length > max_bytes {
        return Err(TextReplaceError::Budget);
    }
    if length > text.len() {
        let growth = length
            .checked_sub(text.len())
            .ok_or(TextReplaceError::Capacity)?;
        text.try_reserve(growth)
            .map_err(|_| TextReplaceError::Capacity)?;
    }
    text.replace_range(span, replacement);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn replaces_complete_utf8_span_with_valid_text() {
        let mut text = String::from("a日b");
        assert_eq!(checked_text_replace(&mut text, 1..4, "é", 4), Ok(()));
        assert_eq!(text, "aéb");
    }

    #[test]
    fn malformed_boundary_and_budget_failure_leave_text_unchanged() {
        let mut text = String::from("a日b");
        assert_eq!(
            checked_text_replace(&mut text, 2..4, "x", 10),
            Err(TextReplaceError::Span)
        );
        assert_eq!(text, "a日b");
        assert_eq!(
            checked_text_replace(&mut text, 1..4, "long", 3),
            Err(TextReplaceError::Budget)
        );
        assert_eq!(text, "a日b");
    }
}
