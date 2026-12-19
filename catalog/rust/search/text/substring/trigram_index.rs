//! In memory trigram index.

use std::collections::{BTreeMap, BTreeSet};
/// Immutable substring index over borrowed text.
#[derive(Debug)]
pub struct TrigramIndex<'a> {
    documents: BTreeMap<u64, &'a str>,
    postings: BTreeMap<&'a [u8], BTreeSet<u64>>,
}
/// Index documents for exact substring search with verified candidates.
/// Case sensitive byte trigrams. A short query scans all documents. Empty matches all. Last text wins duplicate IDs.
#[must_use]
pub fn trigram_index<'a>(documents: impl IntoIterator<Item = (u64, &'a str)>) -> TrigramIndex<'a> {
    let documents: BTreeMap<_, _> = documents.into_iter().collect();
    let mut postings = BTreeMap::<_, BTreeSet<_>>::new();
    for (&id, text) in &documents {
        for gram in text.as_bytes().windows(3) {
            postings.entry(gram).or_default().insert(id);
        }
    }
    TrigramIndex {
        documents,
        postings,
    }
}
impl TrigramIndex<'_> {
    /// Verifies candidate texts and returns matching IDs in ascending order.
    #[must_use]
    pub fn find(&self, query: &str) -> Vec<u64> {
        let mut smallest: Option<&BTreeSet<u64>> = None;
        for gram in query.as_bytes().windows(3) {
            let Some(ids) = self.postings.get(gram) else {
                return Vec::new();
            };
            if smallest.is_none_or(|seen| ids.len() < seen.len()) {
                smallest = Some(ids);
            }
        }
        if let Some(ids) = smallest {
            ids.iter()
                .copied()
                .filter(|id| self.documents[id].contains(query))
                .collect()
        } else {
            self.documents
                .iter()
                .filter_map(|(&id, text)| text.contains(query).then_some(id))
                .collect()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn verifies_grams_in_order_and_drops_overwritten_documents() {
        let index = trigram_index([(3, "abcd"), (1, "abc_bcd"), (2, "abcd"), (3, "a")]);
        assert_eq!(index.find("abcd"), [2]);
        assert_eq!(index.find("a"), [1, 2, 3]);
    }

    #[test]
    fn matches_a_direct_scan_for_short_and_multibyte_queries() {
        let docs = [(1, "🍋abc"), (2, "École"), (3, ""), (4, "abc🍋")];
        let index = trigram_index(docs);
        for q in ["", "É", "🍋a", "abc", "z", "abc🍋", "🍋"] {
            let expected: Vec<_> = docs
                .iter()
                .filter_map(|(id, text)| text.contains(q).then_some(*id))
                .collect();
            assert_eq!(index.find(q), expected);
        }
    }
}
