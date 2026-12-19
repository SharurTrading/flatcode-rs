//! Filtered all-word search.

use crate::{
    all_terms::all_terms, facet_filter::facet_filter, facet_totals::facet_totals,
    term_postings::TermPostings,
};
use std::collections::{BTreeMap, BTreeSet};
/// Intersect indexed word matches with grouped facet filters and report counts for the remaining IDs.
/// Whitespace browses the supplied universe. Any tag in each nonempty group may match. Counts include every active filter.
#[must_use]
pub fn faceted_search<'a, K: Ord>(
    words: &TermPostings,
    scope: &BTreeSet<u64>,
    tags: &'a BTreeMap<K, BTreeSet<u64>>,
    query: &str,
    filters: &[Vec<K>],
) -> (BTreeSet<u64>, BTreeMap<&'a K, usize>) {
    let mut ids = facet_filter(scope, tags, filters);
    if !query.trim().is_empty() {
        let matching = all_terms(words, query);
        ids.retain(|id| matching.contains(id));
    }
    let counts = facet_totals(tags, &ids);
    (ids, counts)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn word_and_tag_constraints_both_affect_counts() {
        let mut words = TermPostings::default();
        for (id, text) in [(1, "beach"), (2, "beach park"), (3, "park")] {
            words.replace(id, text);
        }
        let tags = BTreeMap::from([
            ("north", BTreeSet::from([2, 3])),
            ("free", BTreeSet::from([1, 2])),
        ]);
        let (ids, counts) = faceted_search(
            &words,
            &BTreeSet::from([1, 2, 3]),
            &tags,
            "park",
            &[vec!["free"]],
        );
        assert_eq!(ids, BTreeSet::from([2]));
        assert_eq!(counts, BTreeMap::from([(&"free", 1), (&"north", 1)]));
    }

    #[test]
    fn blank_query_keeps_scoped_records_without_words() {
        let scope = BTreeSet::from([5]);
        assert_eq!(
            faceted_search::<u8>(&TermPostings::default(), &scope, &BTreeMap::new(), " ", &[]).0,
            scope
        );
    }
}
