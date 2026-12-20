//! Popular prefix suggestions.

use self::{term_postings::TermPostings, top_k::top_k};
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

pub mod top_k {
    //! Deterministic ranking with a bounded result size.

    /// Returns up to `k` references to the highest-ranked elements.
    ///
    /// Results are in descending order by the key returned from `rank`, using its
    /// `Ord` implementation. Ties preserve input order, including at the cutoff.
    /// A nonzero `k` calls `rank` once per element in input order. A zero `k` returns
    /// an empty result without calling `rank`. When `k` exceeds the input length,
    /// all elements are returned in rank order.
    #[must_use]
    pub fn top_k<'a, T, K: Ord>(
        items: &'a [T],
        k: usize,
        mut rank: impl FnMut(&'a T) -> K,
    ) -> Vec<&'a T> {
        if k == 0 {
            return Vec::new();
        }

        let mut ranked: Vec<_> = items.iter().map(|item| (rank(item), item)).collect();
        ranked.sort_by(|left, right| right.0.cmp(&left.0));
        ranked.into_iter().take(k).map(|(_, item)| item).collect()
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn ranks_once_per_item_and_keeps_input_order_for_ties() {
            let items = [("first", 5), ("second", 9), ("third", 5), ("fourth", 2)];
            let mut visited = Vec::new();
            let selected = top_k(&items, 2, |item| {
                visited.push(item);
                item.1
            });
            assert_eq!(visited, items.iter().collect::<Vec<_>>());
            assert_eq!(selected, [&items[1], &items[0]]);
            assert!(std::ptr::eq(selected[1], std::ptr::from_ref(&items[0])));
        }

        #[test]
        fn supports_oversized_and_empty_selections() {
            let items = [("first", 5), ("second", 9), ("third", 5), ("fourth", 2)];
            assert_eq!(
                top_k(&items, usize::MAX, |item| item.1),
                [&items[1], &items[0], &items[2], &items[3]]
            );
            assert_eq!(top_k(&items, 1, |_| 0), [&items[0]]);
            assert_eq!(top_k(&[] as &[u8], 5, |item| *item), [] as [&u8; 0]);
        }

        #[test]
        fn zero_selection_does_not_visit_items() {
            let items = [("first", 5), ("second", 9), ("third", 5), ("fourth", 2)];
            let mut visited = Vec::new();
            assert_eq!(
                top_k(&items, 0, |item| visited.push(item)),
                [] as [&(&str, i32); 0]
            );
            assert_eq!(visited, [] as [&(&str, i32); 0]);
        }

        #[test]
        fn supports_borrowed_rank_keys() {
            let owned = [String::from("a"), String::from("b")];
            assert_eq!(top_k(&owned, 1, String::as_str), [&owned[1]]);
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
        #[cfg(test)]
        fn counts(&self, word: &str) -> Option<&BTreeMap<u64, usize>> {
            self.words.get(word)
        }
        /// Enumerates lowercase words matching this exact prefix in lexical order.
        pub fn prefix<'a>(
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
