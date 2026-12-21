//! Apply a validated batch of UTF-8 replacements using original byte coordinates and return the previous text for undo.

use std::ops::Range;

/// One replacement expressed in original UTF-8 byte coordinates.
pub struct TextEdit<'a> {
    /// Half-open byte span to replace.
    pub span: Range<usize>,
    /// Replacement text to insert.
    pub replacement: &'a str,
}

/// Invalid edit batch or inability to create its result.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TextEditFailure {
    /// Edit span is outside the source, inverted or not on UTF-8 boundaries.
    Span(usize),
    /// Edit overlaps an earlier range or violates source order.
    Order(usize),
    /// Result exceeds the caller byte budget.
    Budget,
    /// Result length or allocation cannot be represented.
    Capacity,
}

/// Validate and apply all edits atomically, returning the previous owned text.
///
/// # Errors
/// Rejects invalid spans, overlaps, budget and storage failures before modifying original text.
pub fn apply_text_edit_batch(
    text: &mut String,
    edits: &[TextEdit<'_>],
    max_bytes: usize,
) -> Result<String, TextEditFailure> {
    let (mut prior, mut removed, mut inserted) = (0_usize, 0_usize, 0_usize);
    for (index, edit) in edits.iter().enumerate() {
        if text.get(edit.span.clone()).is_none() {
            return Err(TextEditFailure::Span(index));
        }
        if edit.span.start < prior {
            return Err(TextEditFailure::Order(index));
        }
        removed = removed
            .checked_add(edit.span.len())
            .ok_or(TextEditFailure::Capacity)?;
        inserted = inserted
            .checked_add(edit.replacement.len())
            .ok_or(TextEditFailure::Capacity)?;
        prior = edit.span.end;
    }
    let length = text
        .len()
        .checked_sub(removed)
        .and_then(|remaining| remaining.checked_add(inserted))
        .ok_or(TextEditFailure::Capacity)?;
    if length > max_bytes {
        return Err(TextEditFailure::Budget);
    }
    let mut replacement = String::new();
    replacement
        .try_reserve_exact(length)
        .map_err(|_| TextEditFailure::Capacity)?;
    let mut cursor = 0;
    for edit in edits {
        replacement.push_str(&text[cursor..edit.span.start]);
        replacement.push_str(edit.replacement);
        cursor = edit.span.end;
    }
    replacement.push_str(&text[cursor..]);
    Ok(std::mem::replace(text, replacement))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uses_original_byte_coordinates_and_retains_previous_text() {
        let mut text = String::from("a日bc");
        let edits = [
            TextEdit {
                span: 1..4,
                replacement: "é",
            },
            TextEdit {
                span: 5..5,
                replacement: "1",
            },
            TextEdit {
                span: 5..5,
                replacement: "2",
            },
        ];
        let prior = apply_text_edit_batch(&mut text, &edits, 7).expect("valid");
        assert_eq!(prior, "a日bc");
        assert_eq!(text, "aéb12c");
    }

    #[test]
    fn rejects_overlaps_bad_boundaries_and_budget_without_mutating_text() {
        let mut text = String::from("a日bc");
        let edits = [
            TextEdit {
                span: 0..4,
                replacement: "x",
            },
            TextEdit {
                span: 1..4,
                replacement: "y",
            },
        ];
        assert_eq!(
            apply_text_edit_batch(&mut text, &edits, 20),
            Err(TextEditFailure::Order(1))
        );
        let edits = [TextEdit {
            span: 2..4,
            replacement: "x",
        }];
        assert_eq!(
            apply_text_edit_batch(&mut text, &edits, 20),
            Err(TextEditFailure::Span(0))
        );
        let edits = [TextEdit {
            span: 0..1,
            replacement: "long",
        }];
        assert_eq!(
            apply_text_edit_batch(&mut text, &edits, 6),
            Err(TextEditFailure::Budget)
        );
        assert_eq!(text, "a日bc");
    }
}
