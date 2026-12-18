//! UTF-8 search term spans.

use std::ops::Range;
/// Returns nonempty byte ranges, always aligned to UTF-8 character boundaries.
#[must_use]
pub fn term_spans(text: &str) -> Vec<Range<usize>> {
    let mut spans = Vec::new();
    let mut start = None;
    for (offset, ch) in text.char_indices() {
        if ch.is_alphanumeric() {
            start.get_or_insert(offset);
        } else if let Some(from) = start.take() {
            spans.push(from..offset);
        }
    }
    if let Some(from) = start {
        spans.push(from..text.len());
    }
    spans
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn finds_unicode_term_byte_ranges() {
        assert_eq!(term_spans(" ß2_東!é"), vec![1..4, 5..8, 9..11]);
    }

    #[test]
    fn punctuation_has_no_terms() {
        assert_eq!(term_spans("_!"), Vec::<Range<usize>>::new());
    }
}
