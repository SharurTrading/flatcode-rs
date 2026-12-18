//! Display highlight segments.

use std::ops::Range;
/// Returns nonempty (text, highlighted) segments, or none for invalid ranges.
#[must_use]
pub fn highlight_segments<'a>(
    text: &'a str,
    spans: &[Range<usize>],
) -> Option<Vec<(&'a str, bool)>> {
    let mut spans = spans.to_vec();
    spans.sort_unstable_by_key(|r| r.start);
    let mut segments = Vec::new();
    let mut cursor = 0;
    let mut end = 0;
    for span in spans {
        text.get(span.clone())?;
        if span.is_empty() {
            continue;
        }
        if span.start > end {
            if cursor < end {
                segments.push((&text[cursor..end], true));
            }
            segments.push((&text[end..span.start], false));
            cursor = span.start;
        }
        end = end.max(span.end);
    }
    if cursor < end {
        segments.push((&text[cursor..end], true));
    }
    if end < text.len() {
        segments.push((&text[end..], false));
    }
    Some(segments)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn merges_overlapping_and_adjacent_highlights() {
        assert_eq!(
            highlight_segments("aβcd!", &[3..5, 1..3, 3..4]),
            Some(vec![("a", false), ("βcd", true), ("!", false)])
        );
    }

    #[test]
    fn rejects_range_splitting_a_character() {
        assert_eq!(highlight_segments("β", &[0..1, 1..1]), None);
    }

    #[test]
    fn unmatched_text_is_unhighlighted_and_empty_text_has_no_segments() {
        assert_eq!(highlight_segments("abc", &[]), Some(vec![("abc", false)]));
        assert_eq!(highlight_segments("", &[]), Some(vec![]));
    }
}
