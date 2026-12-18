//! An owned collection with a synchronized, ranked text index.

use crate::{page_range::page_range, search_page::search_page, term_postings::TermPostings};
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
    pub fn get(&self, id: u64) -> Option<&T> {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn contract() {
        #[derive(Debug, PartialEq, Eq)]
        struct Order(u64);

        let mut orders = RecordIndex::default();
        let one = NonZeroUsize::MIN;
        assert_eq!(orders.replace(9, Order(10), "red apple"), None);
        orders.replace(5, Order(20), "apple");
        orders.replace(2, Order(30), "APPLE apple");
        orders.replace(3, Order(40), "");
        assert_eq!(orders.page("apple red", 0, one), (3, vec![9]));
        assert_eq!(orders.page("apple", 0, one), (3, vec![2]));
        assert_eq!(orders.page("apple", 1, one), (3, vec![5]));
        assert_eq!(orders.page("apple", usize::MAX, one), (3, vec![]));
        assert_eq!(orders.page("  ", 1, one), (4, vec![3]));
        assert_eq!(orders.page("", usize::MAX, one), (4, vec![]));

        assert_eq!(orders.replace(2, Order(50), "pear"), Some(Order(30)));
        assert_eq!(orders.get(2), Some(&Order(50)));
        assert_eq!(orders.page("apple", 0, one), (2, vec![5]));
        assert_eq!(orders.page("pear", 0, one), (1, vec![2]));
        assert_eq!(orders.remove(2), Some(Order(50)));
        assert_eq!(orders.remove(2), None);
        assert_eq!(orders.get(2), None);
        assert_eq!(orders.page("pear", 0, one), (0, vec![]));
        assert_eq!(orders.page("", 0, one), (3, vec![3]));
    }
}
