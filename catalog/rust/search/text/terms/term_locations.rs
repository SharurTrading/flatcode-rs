//! Normalized term locations.

use crate::term_spans::term_spans;
use std::{collections::BTreeMap, ops::Range};
/// Returns original byte spans in source order for each lowercase word.
#[must_use]
pub fn term_locations(text: &str) -> BTreeMap<String, Vec<Range<usize>>> {
    let mut index = BTreeMap::<_, Vec<_>>::new();
    for span in term_spans(text) {
        index
            .entry(text[span.clone()].to_lowercase())
            .or_default()
            .push(span);
    }
    index
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn normalizes_terms_while_preserving_original_utf8_byte_ranges() {
        let found = term_locations("İ_İ i");
        assert_eq!(found.get("i\u{307}"), Some(&vec![0..2, 3..5]));
        assert_eq!(
            found.get("i").map(Vec::as_slice),
            Some(std::slice::from_ref(&(6..7)))
        );
    }

    #[test]
    fn empty_text_has_no_terms() {
        assert!(term_locations("").is_empty());
    }
}
