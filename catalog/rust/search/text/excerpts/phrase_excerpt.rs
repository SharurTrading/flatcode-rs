//! Highlighted phrase excerpt.

use crate::{
    context_range::context_range, highlight_segments::highlight_segments,
    phrase_spans::phrase_spans,
};
/// Returns borrowed segments from the first matching window with complete matches marked.
#[must_use]
pub fn phrase_excerpt<'a>(
    text: &'a str,
    query: &str,
    radius: usize,
) -> Option<Vec<(&'a str, bool)>> {
    let hits = phrase_spans(text, query);
    let window = context_range(text, hits.first()?.clone(), radius)?;
    let spans: Vec<_> = hits
        .into_iter()
        .take_while(|h| h.end <= window.end)
        .map(|h| h.start.saturating_sub(window.start)..h.end.saturating_sub(window.start))
        .collect();
    highlight_segments(text.get(window)?, &spans)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn highlights_case_insensitive_whole_terms_and_keeps_context() {
        assert_eq!(
            phrase_excerpt("é: GO! go now", "go", 4),
            Some(vec![
                ("é: ", false),
                ("GO", true),
                ("! ", false),
                ("go", true)
            ])
        );
    }

    #[test]
    fn does_not_match_substrings_within_a_word() {
        assert_eq!(phrase_excerpt("redo", "do", 1), None);
    }

    #[test]
    fn merges_overlapping_phrase_highlights() {
        assert_eq!(
            phrase_excerpt("go-go-go", "go go", 4),
            Some(vec![("go-go-go", true)])
        );
    }
}
