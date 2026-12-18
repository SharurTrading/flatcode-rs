//! Bounded text excerpt.

use std::ops::Range;
/// Returns a valid byte range with at most the requested number of extra scalars per side.
#[must_use]
pub fn context_range(text: &str, hit: Range<usize>, radius: usize) -> Option<Range<usize>> {
    text.get(hit.clone())?;
    let before = &text[..hit.start];
    let after = &text[hit.end..];
    let start = before
        .char_indices()
        .rev()
        .take(radius)
        .last()
        .map_or(hit.start, |(offset, _)| offset);
    let extra = after
        .char_indices()
        .nth(radius)
        .map_or(after.len(), |(offset, _)| offset);
    Some(start..hit.end.checked_add(extra)?)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn expands_context_by_unicode_characters_and_clamps_to_text() {
        assert_eq!(context_range("aβcd👀e", 3..5, 1), Some(1..9));
        assert_eq!(context_range("aβcd", 3..3, usize::MAX), Some(0..5));
        assert_eq!(context_range("aβcd", 3..4, 0), Some(3..4));
    }

    #[test]
    fn returns_none_for_range_splitting_a_character() {
        assert_eq!(context_range("β", 0..1, 2), None);
    }
}
