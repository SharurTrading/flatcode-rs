//! Indexed phrase matching.

use crate::{all_terms::all_terms, phrase_spans::phrase_spans, term_postings::TermPostings};
use std::{collections::BTreeMap, ops::Range};
/// Narrow by word postings and verify the complete phrase in each candidate text.
/// Provide text from the same index snapshot. Ignore missing rows. Return every matching byte span keyed by document ID.
#[must_use]
pub fn phrase_candidates<'a>(
    index: &TermPostings,
    query: &str,
    text: impl Fn(u64) -> Option<&'a str>,
) -> BTreeMap<u64, Vec<Range<usize>>> {
    all_terms(index, query)
        .into_iter()
        .filter_map(|id| {
            let matches = phrase_spans(text(id)?, query);
            (!matches.is_empty()).then_some((id, matches))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn verifies_order_and_keeps_all_occurrences() {
        let mut index = TermPostings::default();
        let texts = BTreeMap::from([
            (1, "sea blue"),
            (2, "blue sea blue sea"),
            (3, "blue car sea"),
        ]);
        for (&id, &text) in &texts {
            index.replace(id, text);
        }
        assert_eq!(
            phrase_candidates(&index, "Blue sea", |id| texts.get(&id).copied()),
            BTreeMap::from([(2, vec![0..8, 9..17])])
        );
    }

    #[test]
    fn unavailable_text_is_never_assumed_to_match() {
        let mut index = TermPostings::default();
        index.replace(1, "sea");
        assert_eq!(phrase_candidates(&index, "sea", |_| None), BTreeMap::new());
    }
}
