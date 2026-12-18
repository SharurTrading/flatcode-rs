//! Distinct word relevance.

use crate::{term_locations::term_locations, term_postings::TermPostings};
use std::collections::BTreeMap;
/// Maps each matching document ID to (distinct matching words, combined occurrences).
#[must_use]
pub fn term_scores(index: &TermPostings, query: &str) -> BTreeMap<u64, (usize, usize)> {
    let mut scores = BTreeMap::<_, (usize, usize)>::new();
    for term in term_locations(query).keys() {
        if let Some(postings) = index.counts(term) {
            for (&id, &count) in postings {
                let (matched, total) = scores.entry(id).or_default();
                *matched = matched.saturating_add(1);
                *total = total.saturating_add(count);
            }
        }
    }
    scores
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn counts_distinct_query_terms_and_total_term_frequency() {
        let mut index = TermPostings::default();
        index.replace(2, "blue blue");
        index.replace(3, "blue moon");
        assert_eq!(
            term_scores(&index, "Blue moon moon"),
            BTreeMap::from([(2, (1, 2)), (3, (2, 2))])
        );
    }

    #[test]
    fn empty_query_has_no_scores() {
        let mut index = TermPostings::default();
        index.replace(2, "blue blue");
        index.replace(3, "blue moon");
        assert!(term_scores(&index, "").is_empty());
    }
}
