//! Ranked local search page.

use crate::{ranked_page::ranked_page, term_postings::TermPostings, term_scores::term_scores};
use std::num::NonZeroUsize;
/// Returns (total hits, IDs on this page) with ascending ID ties.
#[must_use]
pub fn search_page(
    index: &TermPostings,
    query: &str,
    page: usize,
    size: NonZeroUsize,
) -> (usize, Vec<u64>) {
    let matches: Vec<_> = term_scores(index, query).into_iter().collect();
    let ranked = ranked_page(&matches, |entry| entry.1, page, size);
    (
        ranked.total,
        ranked.rows.into_iter().map(|entry| entry.0).collect(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ranks_by_distinct_term_matches_then_frequency_and_paginates() {
        let mut index = TermPostings::default();
        index.replace(9, "blue moon");
        index.replace(3, "blue blue blue");
        index.replace(1, "moon moon moon");
        let size = NonZeroUsize::new(2).expect("positive");
        assert_eq!(search_page(&index, "blue moon", 0, size), (3, vec![9, 1]));
        assert_eq!(search_page(&index, "blue moon", 1, size), (3, vec![3]));
        assert_eq!(
            search_page(&index, "blue moon", usize::MAX, size),
            (3, vec![])
        );
    }

    #[test]
    fn removing_document_updates_page_and_total() {
        let mut index = TermPostings::default();
        index.replace(9, "blue moon");
        index.replace(3, "blue blue blue");
        index.replace(1, "moon moon moon");
        let size = NonZeroUsize::new(2).expect("positive");
        index.remove(9);
        assert_eq!(search_page(&index, "blue moon", 0, size), (2, vec![1, 3]));
    }
}
