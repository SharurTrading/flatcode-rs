//! Consecutive word matching.

use crate::term_spans::term_spans;
use std::ops::Range;
/// Returns byte spans for all matching sequences of words, including overlaps.
#[must_use]
pub fn phrase_spans(text: &str, query: &str) -> Vec<Range<usize>> {
    let terms: Vec<_> = term_spans(query)
        .into_iter()
        .map(|range| query[range].to_lowercase())
        .collect();
    if terms.is_empty() {
        return Vec::new();
    }
    term_spans(text)
        .windows(terms.len())
        .filter_map(|window| {
            if window
                .iter()
                .zip(&terms)
                .all(|(span, term)| text[span.clone()].to_lowercase() == *term)
            {
                Some(window.first()?.start..window.last()?.end)
            } else {
                None
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn returns_overlapping_case_insensitive_phrase_spans() {
        assert_eq!(phrase_spans("Go-go GO gone", "go go"), vec![0..5, 3..8]);
    }

    #[test]
    fn returns_no_spans_for_empty_terms_or_substrings() {
        assert_eq!(phrase_spans("a", "!"), Vec::<Range<usize>>::new());
        assert_eq!(phrase_spans("some", "me"), Vec::<Range<usize>>::new());
    }
}
