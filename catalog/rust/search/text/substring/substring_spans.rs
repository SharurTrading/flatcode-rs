//! Case insensitive substring highlights.

use std::ops::Range;
/// Map overlapping lowercase matches back to byte ranges in the original UTF-8 text.
/// Lowercase per Unicode scalar. Include full scalars even for partial expansions. An empty query has no spans.
#[must_use]
pub fn substring_spans(text: &str, query: &str) -> Vec<Range<usize>> {
    let needle: Vec<_> = query.chars().flat_map(char::to_lowercase).collect();
    if needle.is_empty() {
        return Vec::new();
    }
    let mut lowered = Vec::new();
    let mut origins = Vec::new();
    for (start, ch) in text.char_indices() {
        for lower in ch.to_lowercase() {
            lowered.push(lower);
            origins.push(start..start.saturating_add(ch.len_utf8()));
        }
    }
    let mut matches: Vec<_> = lowered
        .windows(needle.len())
        .zip(origins.windows(needle.len()))
        .filter(|(chars, _)| *chars == needle)
        .filter_map(|(_, ranges)| Some(ranges.first()?.start..ranges.last()?.end))
        .collect();
    matches.dedup();
    matches
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_overlaps_after_multibyte_prefixes() {
        assert_eq!(substring_spans("🍋Banana", "ANA"), [5..8, 7..10]);
        assert_eq!(substring_spans("a", ""), Vec::<Range<usize>>::new());
    }

    #[test]
    fn a_lowercase_expansion_still_highlights_complete_source_characters() {
        let text = "İxİ";
        assert_eq!(substring_spans(text, "i"), [0..2, 3..5]);
        for span in substring_spans(text, "\u{307}") {
            assert_eq!(&text[span], "İ");
        }
    }
}
