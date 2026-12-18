//! Popular prefix suggestions.

use crate::{term_postings::TermPostings, top_k::top_k};
/// Returns borrowed matching words and document frequencies, up to the supplied count.
#[must_use]
pub fn suggest_terms<'a>(
    index: &'a TermPostings,
    prefix: &'a str,
    limit: usize,
) -> Vec<(&'a str, usize)> {
    if limit == 0 {
        return Vec::new();
    }
    let counts: Vec<_> = index
        .prefix(prefix)
        .map(|(word, docs)| (word, docs.len()))
        .collect();
    top_k(&counts, limit, |(_, count)| *count)
        .into_iter()
        .copied()
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ranks_prefix_suggestions_by_document_frequency_and_term_order() {
        let mut index = TermPostings::default();
        index.replace(2, "do dog dog dolphin");
        index.replace(3, "dolphin");
        assert_eq!(
            suggest_terms(&index, "do", 2),
            vec![("dolphin", 2), ("do", 1)]
        );
    }

    #[test]
    fn returns_no_suggestions_for_zero_limit_or_unmatched_prefix() {
        let mut index = TermPostings::default();
        index.replace(2, "do dog dog dolphin");
        index.replace(3, "dolphin");
        assert_eq!(suggest_terms(&index, "", 0), Vec::<(&str, usize)>::new());
        assert_eq!(suggest_terms(&index, "x", 2), Vec::<(&str, usize)>::new());
    }
}
