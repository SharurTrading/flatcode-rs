//! An owned collection with a synchronized, ranked text index.

use self::{page_range::page_range, search_page::search_page, term_postings::TermPostings};
use std::{collections::BTreeMap, num::NonZeroUsize};

/// Owns application records by stable ID. Supply fresh text on every replacement.
#[derive(Debug)]
pub struct RecordIndex<T> {
    records: BTreeMap<u64, T>,
    terms: TermPostings,
}

impl<T> Default for RecordIndex<T> {
    fn default() -> Self {
        Self {
            records: BTreeMap::new(),
            terms: TermPostings::default(),
        }
    }
}

impl<T> RecordIndex<T> {
    /// Inserts a record or replaces both its value and indexed words, returning its previous value.
    pub fn replace(&mut self, id: u64, record: T, text: &str) -> Option<T> {
        self.terms.replace(id, text);
        self.records.insert(id, record)
    }

    /// Removes a record and all its words, returning the removed value.
    pub fn remove(&mut self, id: u64) -> Option<T> {
        self.terms.remove(id);
        self.records.remove(&id)
    }

    /// Borrows a record in the current collection.
    #[must_use]
    #[cfg(test)]
    fn get(&self, id: u64) -> Option<&T> {
        self.records.get(&id)
    }

    /// Returns the total and one zero-based page of IDs. Blank queries browse all IDs in order.
    /// Other queries rank any-word hits by distinct words, then occurrences, then ascending ID.
    /// Resolve IDs before mutating the collection. A page past the end retains the total.
    #[must_use]
    pub fn page(&self, query: &str, page: usize, size: NonZeroUsize) -> (usize, Vec<u64>) {
        if !query.trim().is_empty() {
            return search_page(&self.terms, query, page, size);
        }
        let total = self.records.len();
        let range = page_range(total, page, size);
        let ids = self
            .records
            .keys()
            .skip(range.start)
            .take(range.len())
            .copied()
            .collect();
        (total, ids)
    }
}

pub mod page_range {
    //! Clipped ranges for zero-based slice pagination.

    use std::{num::NonZeroUsize, ops::Range};

    /// Returns the half-open slice range for the zero-based `page_index`.
    ///
    /// Supply the slice length as `item_count`. The last page is clipped to the
    /// length, and pages starting at or beyond the end return `item_count..item_count`.
    /// The page size must be positive, as enforced by its type. The result is valid
    /// even when calculating the requested page's offset would overflow `usize`.
    #[must_use]
    pub fn page_range(
        item_count: usize,
        page_index: usize,
        page_size: NonZeroUsize,
    ) -> Range<usize> {
        let start = page_index.saturating_mul(page_size.get()).min(item_count);
        let end = start.saturating_add(page_size.get()).min(item_count);
        start..end
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn returns_full_and_partial_pages_without_exceeding_length() {
            let items = ['a', 'b', 'c', 'd', 'e'];
            let size = NonZeroUsize::new(2).expect("positive fixture size");
            assert_eq!(items[page_range(items.len(), 0, size)], ['a', 'b']);
            assert_eq!(items[page_range(items.len(), 1, size)], ['c', 'd']);
            assert_eq!(items[page_range(items.len(), 2, size)], ['e']);
        }

        #[test]
        fn out_of_range_pages_are_empty_even_for_maximum_index() {
            let items = ['a', 'b', 'c', 'd', 'e'];
            let size = NonZeroUsize::new(2).expect("positive fixture size");
            assert_eq!(page_range(4, 2, size), 4..4);
            assert_eq!(page_range(5, 3, size), 5..5);
            assert_eq!(page_range(0, 0, size), 0..0);
            assert_eq!(page_range(items.len(), usize::MAX, size), 5..5);
        }

        #[test]
        fn handles_maximum_page_size_and_end_without_overflow() {
            let size = NonZeroUsize::new(2).expect("positive fixture size");
            let largest_size = NonZeroUsize::new(usize::MAX).expect("positive fixture size");
            assert_eq!(page_range(5, 0, largest_size), 0..5);
            assert_eq!(page_range(usize::MAX, 0, largest_size), 0..usize::MAX);
            let half = usize::MAX / 2;
            assert_eq!(
                page_range(usize::MAX, half, size),
                (usize::MAX - 1)..usize::MAX
            );
        }

        #[test]
        fn rejects_zero_page_size() {
            assert!(NonZeroUsize::new(0).is_none());
        }
    }
}

pub mod ranked_page {
    //! Stable descending ranking and zero-based pagination of borrowed records.
    //!
    //! For scored rows, `ranked_page(&rows, |row| row.score, 0, size)` selects the
    //! highest-scoring first page given a positive `size`.

    use super::page_range::page_range;
    use std::num::NonZeroUsize;

    /// A requested page of ranked references and the total number of input rows.
    #[derive(Debug, PartialEq, Eq)]
    pub struct RankedPage<'a, T> {
        /// The references on the requested page in rank order.
        pub rows: Vec<&'a T>,
        /// The number of input rows before pagination.
        pub total: usize,
    }

    /// Ranks all input records and selects the requested zero-based page.
    ///
    /// Calls `rank` once per element in iterator order, then sorts by descending
    /// rank, retaining iterator order for ties. The iterator must be finite and
    /// rank keys must obey `Ord`. Returns a clipped last page, or empty rows for
    /// empty input or an out-of-range page index (including overflowing offsets).
    /// The page size must be positive. The total counts every input element,
    /// including duplicates and elements outside the requested page.
    #[must_use]
    pub fn ranked_page<'a, T: 'a, K: Ord>(
        items: impl IntoIterator<Item = &'a T>,
        mut rank: impl FnMut(&'a T) -> K,
        page_index: usize,
        page_size: NonZeroUsize,
    ) -> RankedPage<'a, T> {
        let ranked = {
            let mut ranked: Vec<_> = items.into_iter().map(|item| (rank(item), item)).collect();
            ranked.sort_by(|left, right| right.0.cmp(&left.0));
            ranked
        };
        let total = ranked.len();
        let range = page_range(total, page_index, page_size);
        let rows = ranked
            .into_iter()
            .skip(range.start)
            .take(range.len())
            .map(|(_, item)| item)
            .collect();
        RankedPage { rows, total }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn ranks_by_score_and_keeps_input_order_for_ties() {
            let items = [("a", 4), ("b", 9), ("c", 4), ("d", 0), ("e", 2)];
            let input = [&items[2], &items[1], &items[0], &items[3], &items[4]];
            let size = NonZeroUsize::new(2).expect("positive fixture size");
            let mut visited = Vec::new();
            let first = ranked_page(
                input,
                |item| {
                    visited.push(item);
                    item.1
                },
                0,
                size,
            );
            assert_eq!(visited, input);
            assert_eq!(first.total, 5);
            assert_eq!(first.rows, [&items[1], &items[2]]);
            assert!(std::ptr::eq(first.rows[1], std::ptr::from_ref(&items[2])));
        }

        #[test]
        fn returns_later_partial_and_unbounded_pages() {
            let items = [("a", 4), ("b", 9), ("c", 4), ("d", 0), ("e", 2)];
            let input = [&items[2], &items[1], &items[0], &items[3], &items[4]];
            let size = NonZeroUsize::new(2).expect("positive fixture size");
            let page = |index, size| ranked_page(input, |item| item.1, index, size);
            assert_eq!(page(1, size).rows, [&items[0], &items[4]]);
            assert_eq!(page(2, size).rows, [&items[3]]);
            assert_eq!(page(2, size).total, 5);
            assert_eq!(
                page(0, NonZeroUsize::MAX).rows,
                [&items[1], &items[2], &items[0], &items[4], &items[3]]
            );
        }

        #[test]
        fn out_of_range_pages_still_report_total_and_visit_each_item() {
            let items = [("a", 4), ("b", 9), ("c", 4), ("d", 0), ("e", 2)];
            let input = [&items[2], &items[1], &items[0], &items[3], &items[4]];
            let size = NonZeroUsize::new(2).expect("positive fixture size");
            for index in [3, usize::MAX] {
                let mut visited = Vec::new();
                let beyond = ranked_page(
                    input,
                    |item| {
                        visited.push(item);
                        item.1
                    },
                    index,
                    size,
                );
                assert_eq!(visited, input);
                assert_eq!(beyond.total, 5);
                assert_eq!(beyond.rows, [] as [&(&str, i32); 0]);
            }
        }

        #[test]
        fn empty_input_has_no_rows_and_zero_total() {
            let size = NonZeroUsize::new(2).expect("positive fixture size");
            let empty = ranked_page(std::iter::empty::<&u8>(), |item| *item, 0, size);
            assert_eq!(empty.total, 0);
            assert_eq!(empty.rows, [] as [&u8; 0]);
            assert!(NonZeroUsize::new(0).is_none());
        }

        #[test]
        fn preserves_repeated_references_and_accepts_borrowed_rank_keys() {
            let size = NonZeroUsize::new(2).expect("positive fixture size");
            let names = [String::from("a"), String::from("b")];
            let repeated = ranked_page([&names[0], &names[1], &names[1]], String::as_str, 0, size);
            assert_eq!(repeated.total, 3);
            assert_eq!(repeated.rows, [&names[1], &names[1]]);
        }
    }
}

pub mod search_page {
    //! Ranked local search page.

    use super::{ranked_page::ranked_page, term_postings::TermPostings, term_scores::term_scores};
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
}

pub mod term_locations {
    //! Normalized term locations.

    use super::term_spans::term_spans;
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
}

pub mod term_postings {
    //! Updatable inverted word index.

    use super::term_locations::term_locations;
    use std::collections::{BTreeMap, BTreeSet};
    /// An owned bidirectional index of document IDs and word occurrence counts.
    #[derive(Debug, Default)]
    pub struct TermPostings {
        docs: BTreeMap<u64, BTreeSet<String>>,
        words: BTreeMap<String, BTreeMap<u64, usize>>,
    }
    impl TermPostings {
        /// Inserts a document, dropping all prior terms for this ID.
        pub fn replace(&mut self, id: u64, text: &str) {
            self.remove(id);
            let mut words = BTreeSet::new();
            for (word, spans) in term_locations(text) {
                self.words
                    .entry(word.clone())
                    .or_default()
                    .insert(id, spans.len());
                words.insert(word);
            }
            self.docs.insert(id, words);
        }
        /// Drops the document and prunes empty postings. Reports whether the document existed.
        pub fn remove(&mut self, id: u64) -> bool {
            let Some(words) = self.docs.remove(&id) else {
                return false;
            };
            for word in words {
                if let Some(counts) = self.words.get_mut(&word) {
                    counts.remove(&id);
                    if counts.is_empty() {
                        self.words.remove(&word);
                    }
                }
            }
            true
        }
        /// Looks up a lowercase word and returns counts by document ID.
        #[must_use]
        pub fn counts(&self, word: &str) -> Option<&BTreeMap<u64, usize>> {
            self.words.get(word)
        }
        /// Enumerates lowercase words matching this exact prefix in lexical order.
        #[cfg(test)]
        fn prefix<'a>(
            &'a self,
            prefix: &'a str,
        ) -> impl Iterator<Item = (&'a str, &'a BTreeMap<u64, usize>)> {
            self.words
                .range(prefix.to_owned()..)
                .take_while(move |(word, _)| word.starts_with(prefix))
                .map(|(word, counts)| (word.as_str(), counts))
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        #[test]
        fn replacing_document_updates_counts_and_removing_clears_postings() {
            let mut index = TermPostings::default();
            index.replace(1, "red Red blue");
            index.replace(2, "blue");
            assert_eq!(index.counts("red"), Some(&BTreeMap::from([(1, 2)])));
            index.replace(1, "");
            assert_eq!(index.counts("red"), None);
            assert_eq!(index.counts("blue"), Some(&BTreeMap::from([(2, 1)])));
            assert!(index.remove(1));
            assert!(!index.remove(1));
            assert!(index.remove(2));
            assert_eq!(index.prefix("").count(), 0);
        }
    }
}

pub mod term_scores {
    //! Distinct word relevance.

    use super::{term_locations::term_locations, term_postings::TermPostings};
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
}

pub mod term_spans {
    //! UTF-8 search term spans.

    use std::ops::Range;
    /// Returns nonempty byte ranges, always aligned to UTF-8 character boundaries.
    #[must_use]
    pub fn term_spans(text: &str) -> Vec<Range<usize>> {
        let mut spans = Vec::new();
        let mut start = None;
        for (offset, ch) in text.char_indices() {
            if ch.is_alphanumeric() {
                start.get_or_insert(offset);
            } else if let Some(from) = start.take() {
                spans.push(from..offset);
            }
        }
        if let Some(from) = start {
            spans.push(from..text.len());
        }
        spans
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        #[test]
        fn finds_unicode_term_byte_ranges() {
            assert_eq!(term_spans(" ß2_東!é"), vec![1..4, 5..8, 9..11]);
        }

        #[test]
        fn punctuation_has_no_terms() {
            assert_eq!(term_spans("_!"), Vec::<Range<usize>>::new());
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug, PartialEq, Eq)]
    struct Order(u64);

    fn orders_with_apple_matches() -> RecordIndex<Order> {
        let mut orders = RecordIndex::default();
        assert_eq!(orders.replace(9, Order(10), "red apple"), None);
        orders.replace(5, Order(20), "apple");
        orders.replace(2, Order(30), "APPLE apple");
        orders.replace(3, Order(40), "");
        orders
    }

    #[test]
    fn ranks_search_results_by_relevance_and_paginates_matches() {
        let orders = orders_with_apple_matches();
        let page_size = NonZeroUsize::MIN;
        assert_eq!(orders.page("apple red", 0, page_size), (3, vec![9]));
        assert_eq!(orders.page("apple", 0, page_size), (3, vec![2]));
        assert_eq!(orders.page("apple", 1, page_size), (3, vec![5]));
        assert_eq!(orders.page("apple", usize::MAX, page_size), (3, vec![]));
    }

    #[test]
    fn blank_queries_page_all_records_in_key_order() {
        let orders = orders_with_apple_matches();
        let page_size = NonZeroUsize::MIN;
        assert_eq!(orders.page("  ", 1, page_size), (4, vec![3]));
        assert_eq!(orders.page("", usize::MAX, page_size), (4, vec![]));
    }

    #[test]
    fn replacement_updates_record_and_term_postings() {
        let mut orders = orders_with_apple_matches();
        let page_size = NonZeroUsize::MIN;
        assert_eq!(orders.replace(2, Order(50), "pear"), Some(Order(30)));
        assert_eq!(orders.get(2), Some(&Order(50)));
        assert_eq!(orders.page("apple", 0, page_size), (2, vec![5]));
        assert_eq!(orders.page("pear", 0, page_size), (1, vec![2]));
    }

    #[test]
    fn removes_record_and_postings_and_handles_repeated_removal() {
        let mut orders = orders_with_apple_matches();
        let page_size = NonZeroUsize::MIN;
        assert_eq!(orders.replace(2, Order(50), "pear"), Some(Order(30)));
        assert_eq!(orders.remove(2), Some(Order(50)));
        assert_eq!(orders.remove(2), None);
        assert_eq!(orders.get(2), None);
        assert_eq!(orders.page("pear", 0, page_size), (0, vec![]));
        assert_eq!(orders.page("", 0, page_size), (3, vec![3]));
    }
}
