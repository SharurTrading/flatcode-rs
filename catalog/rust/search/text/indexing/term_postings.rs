//! Updatable inverted word index.

use crate::term_locations::term_locations;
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
