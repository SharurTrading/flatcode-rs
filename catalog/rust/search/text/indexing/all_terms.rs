//! All-word document lookup.

use crate::{term_locations::term_locations, term_postings::TermPostings};
use std::collections::BTreeSet;
/// Returns sorted document IDs containing every query word, ignoring repetitions.
#[must_use]
pub fn all_terms(index: &TermPostings, query: &str) -> BTreeSet<u64> {
    let words = term_locations(query);
    let mut lists = Vec::new();
    for word in words.keys() {
        let Some(entries) = index.counts(word) else {
            return BTreeSet::new();
        };
        lists.push(entries);
    }
    lists.sort_unstable_by_key(|entries| entries.len());
    let Some((smallest, rest)) = lists.split_first() else {
        return BTreeSet::new();
    };
    smallest
        .keys()
        .copied()
        .filter(|id| rest.iter().all(|list| list.contains_key(id)))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn matches_all_distinct_normalized_query_terms() {
        let mut index = TermPostings::default();
        index.replace(1, "blue moon");
        index.replace(2, "blue");
        assert_eq!(all_terms(&index, "Blue BLUE moon"), BTreeSet::from([1]));
    }

    #[test]
    fn returns_no_matches_for_missing_or_empty_terms() {
        let mut index = TermPostings::default();
        index.replace(1, "blue moon");
        index.replace(2, "blue");
        assert!(all_terms(&index, "blue sun").is_empty());
        assert!(all_terms(&index, "!").is_empty());
    }
}
