//! An owned collection with synchronized text and facet indexes.

use crate::{faceted_search::faceted_search, page_range::page_range, term_postings::TermPostings};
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
    pub fn get(&self, id: u64) -> Option<&T> {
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
