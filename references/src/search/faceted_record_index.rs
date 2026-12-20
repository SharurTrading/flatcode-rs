//! An owned collection with synchronized text and facet indexes.

use self::{faceted_search::faceted_search, page_range::page_range, term_postings::TermPostings};
use std::{
    collections::{BTreeMap, BTreeSet},
    num::NonZeroUsize,
};

/// A page of filtered records and the facet counts across all matches.
#[derive(Debug, PartialEq, Eq)]
pub struct FacetedRecordPage<'a, K> {
    /// Number of distinct records satisfying every search constraint.
    pub total: usize,
    /// Record IDs on the requested page, in ascending order.
    pub ids: Vec<u64>,
    /// Counts for all live tags, including tags with zero matching records.
    pub counts: BTreeMap<&'a K, usize>,
}

/// Owns records by stable ID. Supply fresh text and all tags on replacement.
///
/// For in-memory collections with exact, ordered tag keys. Replacing or removing
/// an existing record scans the tag buckets. Search materializes the live IDs.
#[derive(Debug)]
pub struct FacetedRecordIndex<T, K> {
    records: BTreeMap<u64, T>,
    terms: TermPostings,
    tags: BTreeMap<K, BTreeSet<u64>>,
}

impl<T, K> Default for FacetedRecordIndex<T, K> {
    fn default() -> Self {
        Self {
            records: BTreeMap::new(),
            terms: TermPostings::default(),
            tags: BTreeMap::new(),
        }
    }
}

impl<T, K: Ord> FacetedRecordIndex<T, K> {
    /// Replaces a record, its indexed words and its complete set of tags.
    /// Duplicate tags count once. Returns the previous record, if present.
    pub fn replace(
        &mut self,
        id: u64,
        record: T,
        text: &str,
        tags: impl IntoIterator<Item = K>,
    ) -> Option<T> {
        let tags: Vec<_> = tags.into_iter().collect();
        let previous = self.records.insert(id, record);
        if previous.is_some() {
            self.remove_tags(id);
        }
        self.terms.replace(id, text);
        for tag in tags {
            self.tags.entry(tag).or_default().insert(id);
        }
        previous
    }

    /// Removes a record and its word and tag postings, pruning empty tag buckets.
    pub fn remove(&mut self, id: u64) -> Option<T> {
        let record = self.records.remove(&id)?;
        self.terms.remove(id);
        self.remove_tags(id);
        Some(record)
    }

    /// Borrows a record from the current collection.
    #[must_use]
    #[cfg(test)]
    fn get(&self, id: u64) -> Option<&T> {
        self.records.get(&id)
    }

    /// Matches all distinct lowercase alphanumeric query words.
    ///
    /// A whitespace-only query browses all live records; punctuation-only
    /// queries have no matches. Each nonempty filter group requires any of its
    /// exact tags. Groups are combined with AND. Counts describe all filtered
    /// records, including those outside the selected zero-based page.
    #[must_use]
    pub fn page(
        &self,
        query: &str,
        filters: &[Vec<K>],
        page: usize,
        size: NonZeroUsize,
    ) -> FacetedRecordPage<'_, K> {
        let scope = self.records.keys().copied().collect();
        let (matches, counts) = faceted_search(&self.terms, &scope, &self.tags, query, filters);
        let total = matches.len();
        let range = page_range(total, page, size);
        let ids = matches
            .into_iter()
            .skip(range.start)
            .take(range.len())
            .collect();
        FacetedRecordPage { total, ids, counts }
    }

    fn remove_tags(&mut self, id: u64) {
        self.tags.retain(|_, ids| {
            ids.remove(&id);
            !ids.is_empty()
        });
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

pub mod all_terms {
    //! All-word document lookup.

    use super::{term_locations::term_locations, term_postings::TermPostings};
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
}

pub mod facet_filter {
    //! Grouped faceted filtering.

    use std::collections::{BTreeMap, BTreeSet};
    /// Combine alternative tags within each group and require every selected group.
    /// Only narrow the initial candidates. Skip empty groups. Unknown tags match nothing.
    #[must_use]
    pub fn facet_filter<K: Ord>(
        candidates: &BTreeSet<u64>,
        index: &BTreeMap<K, BTreeSet<u64>>,
        groups: &[Vec<K>],
    ) -> BTreeSet<u64> {
        let mut result = candidates.clone();
        for group in groups.iter().filter(|group| !group.is_empty()) {
            result.retain(|id| {
                group
                    .iter()
                    .any(|value| index.get(value).is_some_and(|matches| matches.contains(id)))
            });
        }
        result
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn unions_colors_intersects_sizes_and_cannot_expand_the_candidate_set() {
            let index = BTreeMap::from([
                ("red", BTreeSet::from([1, 2])),
                ("blue", BTreeSet::from([3, 4])),
                ("small", BTreeSet::from([1, 3, 4])),
            ]);
            assert_eq!(
                facet_filter(
                    &BTreeSet::from([1, 2, 3]),
                    &index,
                    &[vec!["red", "blue"], vec!["small"]]
                ),
                BTreeSet::from([1, 3])
            );
        }

        #[test]
        fn empty_and_unknown_choices_have_different_meanings() {
            let ids = BTreeSet::from([1]);
            assert_eq!(facet_filter::<u8>(&ids, &BTreeMap::new(), &[vec![]]), ids);
            assert_eq!(
                facet_filter(&ids, &BTreeMap::new(), &[vec![7]]),
                BTreeSet::new()
            );
        }
    }
}

pub mod facet_totals {
    //! Facet counts for current results.

    use std::collections::{BTreeMap, BTreeSet};
    /// Count distinct matching documents for every tag within a candidate set.
    /// Retain known tags with zero matches. Unknown document IDs never contribute.
    #[must_use]
    pub fn facet_totals<'a, K: Ord>(
        index: &'a BTreeMap<K, BTreeSet<u64>>,
        results: &BTreeSet<u64>,
    ) -> BTreeMap<&'a K, usize> {
        index
            .iter()
            .map(|(tag, ids)| (tag, ids.intersection(results).count()))
            .collect()
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn a_document_contributes_to_each_of_its_facets() {
            let index = BTreeMap::from([
                ("A", BTreeSet::from([1, 2])),
                ("B", BTreeSet::from([2, 3])),
                ("C", BTreeSet::from([4])),
            ]);
            assert_eq!(
                facet_totals(&index, &BTreeSet::from([1, 2, 9])),
                BTreeMap::from([(&"A", 2), (&"B", 1), (&"C", 0)])
            );
        }

        #[test]
        fn an_empty_result_keeps_known_options() {
            let index = BTreeMap::from([(7, BTreeSet::from([1]))]);
            assert_eq!(
                facet_totals(&index, &BTreeSet::new()),
                BTreeMap::from([(&7, 0)])
            );
        }
    }
}

pub mod faceted_search {
    //! Filtered all-word search.

    use super::{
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
                faceted_search::<u8>(&TermPostings::default(), &scope, &BTreeMap::new(), " ", &[])
                    .0,
                scope
            );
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
    struct Product(&'static str);

    #[test]
    fn filters_all_words_and_groups_and_counts_before_paging() {
        let mut products = FacetedRecordIndex::default();
        products.replace(9, Product("large red"), "apple orchard", ["red", "large"]);
        products.replace(
            7,
            Product("small red"),
            "orchard apple",
            ["red", "small", "small"],
        );
        products.replace(2, Product("small blue"), "APPLE ORCHARD", ["blue", "small"]);
        products.replace(4, Product("other blue"), "apple", ["blue", "small"]);
        let filters = [vec!["red", "blue"], vec![], vec!["small"]];
        let page_size = NonZeroUsize::MIN;
        let first = products.page("Apple apple orchard", &filters, 0, page_size);
        assert_eq!(first.total, 2);
        assert_eq!(first.ids, vec![2]);
        assert_eq!(
            first.counts,
            BTreeMap::from([(&"blue", 1), (&"large", 0), (&"red", 1), (&"small", 2)])
        );
        let second = products.page("Apple apple orchard", &filters, 1, page_size);
        assert_eq!(second.ids, vec![7]);
        assert_eq!(second.counts, first.counts);
        let beyond = products.page(
            "Apple apple orchard",
            &filters,
            usize::MAX,
            NonZeroUsize::MAX,
        );
        assert_eq!(beyond.total, 2);
        assert_eq!(beyond.ids, [] as [u64; 0]);
        assert_eq!(beyond.counts, first.counts);
    }

    #[test]
    fn replaces_and_removes_records_and_prunes_their_old_postings() {
        let mut products = FacetedRecordIndex::default();
        assert_eq!(
            products.replace(2, Product("red"), "carrot", ["red", "local"]),
            None
        );
        products.replace(3, Product("green"), "", ["local"]);
        assert_eq!(
            products.replace(2, Product("orange"), "orange", ["orange"]),
            Some(Product("red"))
        );
        assert_eq!(products.get(2), Some(&Product("orange")));
        assert_eq!(products.page("carrot", &[], 0, NonZeroUsize::MAX).total, 0);
        assert_eq!(
            products
                .page("", &[vec!["red"]], 0, NonZeroUsize::MAX)
                .total,
            0
        );
        assert_eq!(
            products.page(" ", &[], 0, NonZeroUsize::MAX).counts,
            BTreeMap::from([(&"local", 1), (&"orange", 1)])
        );
        assert_eq!(products.remove(2), Some(Product("orange")));
        assert_eq!(products.remove(2), None);
        assert_eq!(products.get(2), None);
        assert_eq!(products.page("orange", &[], 0, NonZeroUsize::MAX).total, 0);
        let browse = products.page("", &[], 0, NonZeroUsize::MAX);
        assert_eq!(browse.ids, vec![3]);
        assert_eq!(browse.counts, BTreeMap::from([(&"local", 1)]));
    }

    type Document = (&'static str, &'static [&'static str]);

    fn words(text: &str) -> BTreeSet<String> {
        text.split(|ch: char| !ch.is_alphanumeric())
            .filter(|word| !word.is_empty())
            .map(str::to_lowercase)
            .collect()
    }

    fn compare_with_scan(
        index: &FacetedRecordIndex<Product, &'static str>,
        records: &BTreeMap<u64, Document>,
    ) {
        let selections = [
            vec![],
            vec![vec![]],
            vec![vec!["fruit"]],
            vec![vec!["fruit", "local"]],
            vec![vec!["fruit", "local"], vec!["fresh"]],
            vec![vec!["missing"]],
        ];
        let all_tags: BTreeSet<_> = records
            .values()
            .flat_map(|(_, tags)| tags.iter().copied())
            .collect();
        for query in ["", " \t", "Été", "APPLE apple", "apple pear", "!"] {
            let query_words = words(query);
            for groups in &selections {
                let matching: Vec<_> = records
                    .iter()
                    .filter(|(_, (text, tags))| {
                        (query.trim().is_empty()
                            || (!query_words.is_empty() && query_words.is_subset(&words(text))))
                            && groups.iter().all(|group| {
                                group.is_empty() || group.iter().any(|tag| tags.contains(tag))
                            })
                    })
                    .collect();
                let expected_counts: BTreeMap<_, _> = all_tags
                    .iter()
                    .map(|tag| {
                        (
                            *tag,
                            matching
                                .iter()
                                .filter(|(_, (_, tags))| tags.contains(tag))
                                .count(),
                        )
                    })
                    .collect();
                for page_size in [
                    NonZeroUsize::MIN,
                    NonZeroUsize::new(2).expect("positive fixture size"),
                    NonZeroUsize::MAX,
                ] {
                    for page_number in [0, 1, 2, usize::MAX] {
                        let offset = page_number.saturating_mul(page_size.get());
                        let expected_ids: Vec<_> = matching
                            .iter()
                            .skip(offset)
                            .take(page_size.get())
                            .map(|(id, _)| **id)
                            .collect();
                        let actual = index.page(query, groups, page_number, page_size);
                        let actual_counts: BTreeMap<_, _> = actual
                            .counts
                            .into_iter()
                            .map(|(&tag, count)| (tag, count))
                            .collect();
                        assert_eq!(actual.total, matching.len());
                        assert_eq!(actual.ids, expected_ids);
                        assert_eq!(actual_counts, expected_counts);
                    }
                }
            }
        }
    }

    #[test]
    fn agrees_with_direct_scan_during_insert_replace_and_remove() {
        let mut index = FacetedRecordIndex::default();
        let mut records = BTreeMap::new();
        compare_with_scan(&index, &records);
        let documents: [(u64, Document); 6] = [
            (9, ("apple ÉTÉ", &["fruit", "local", "fruit"])),
            (2, ("apple pear", &["fruit", "fresh"])),
            (7, ("!", &[])),
            (4, ("", &["local"])),
            (9, ("pear", &["fresh"])),
            (4, ("apple", &[])),
        ];
        for (id, (text, tags)) in documents {
            let previous = records
                .insert(id, (text, tags))
                .map(|(old, _)| Product(old));
            assert_eq!(
                index.replace(id, Product(text), text, tags.iter().copied()),
                previous
            );
            compare_with_scan(&index, &records);
        }
        for id in [9, 5, 2, 9, 7, 4] {
            let previous = records.remove(&id).map(|(text, _)| Product(text));
            assert_eq!(index.remove(id), previous);
            compare_with_scan(&index, &records);
        }
    }
}
