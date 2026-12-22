//! Updatable sorted range index mapping ordered numeric or time keys to document IDs.
//!
//! ```rust
//! use app_components::range_filter::RangeFilter;
//!
//! let mut prices = RangeFilter::default();
//! prices.replace(1, 100);
//! prices.replace(2, 250);
//! prices.replace(3, 500);
//!
//! let ids = prices.ids_in_range(100..500);
//! assert_eq!(ids.into_iter().collect::<Vec<_>>(), vec![1, 2]);
//! ```

use std::{
    collections::{BTreeMap, BTreeSet},
    ops::{Bound, RangeBounds},
};

/// Bidirectional index supporting `replace`, `remove` and exact range queries
/// over any ordered key type (`u64`, `i64`, dates, versions, scores).
#[derive(Clone, Debug)]
pub struct RangeFilter<K> {
    docs: BTreeMap<u64, K>,
    buckets: BTreeMap<K, BTreeSet<u64>>,
}

impl<K> Default for RangeFilter<K> {
    fn default() -> Self {
        Self {
            docs: BTreeMap::new(),
            buckets: BTreeMap::new(),
        }
    }
}

impl<K: Ord> RangeFilter<K> {
    /// Number of indexed documents.
    #[must_use]
    pub fn len(&self) -> usize {
        self.docs.len()
    }

    /// Returns `true` when no documents are indexed.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.docs.is_empty()
    }

    /// Inserts or updates a document's indexed key, returning its previous key.
    pub fn replace(&mut self, id: u64, key: K) -> Option<K>
    where
        K: Clone,
    {
        let previous = self.remove(id);
        self.buckets.entry(key.clone()).or_default().insert(id);
        self.docs.insert(id, key);
        previous
    }

    /// Removes a document and prunes empty key buckets.
    pub fn remove(&mut self, id: u64) -> Option<K> {
        let old = self.docs.remove(&id)?;
        if let Some(bucket) = self.buckets.get_mut(&old) {
            bucket.remove(&id);
            if bucket.is_empty() {
                self.buckets.remove(&old);
            }
        }
        Some(old)
    }

    /// Returns all document IDs whose indexed key falls within `bounds`.
    /// Reversed bounds return an empty set rather than panicking.
    #[must_use]
    pub fn ids_in_range(&self, bounds: impl RangeBounds<K>) -> BTreeSet<u64> {
        if is_inverted(bounds.start_bound(), bounds.end_bound()) {
            return BTreeSet::new();
        }
        let mut out = BTreeSet::new();
        for (_, ids) in self.buckets.range(bounds) {
            out.extend(ids.iter().copied());
        }
        out
    }

    /// Narrows `candidates` to documents present in this index whose key lies
    /// within `bounds`. Documents absent from this index are excluded even when
    /// `bounds` is unbounded.
    #[must_use]
    pub fn narrow(&self, candidates: &BTreeSet<u64>, bounds: impl RangeBounds<K>) -> BTreeSet<u64> {
        if is_inverted(bounds.start_bound(), bounds.end_bound()) || candidates.is_empty() {
            return BTreeSet::new();
        }
        candidates
            .iter()
            .copied()
            .filter(|id| self.docs.get(id).is_some_and(|key| bounds.contains(key)))
            .collect()
    }
}

fn is_inverted<K: Ord>(start: Bound<&K>, end: Bound<&K>) -> bool {
    match (start, end) {
        (Bound::Included(lo), Bound::Included(hi)) => lo > hi,
        (Bound::Included(lo) | Bound::Excluded(lo), Bound::Excluded(hi))
        | (Bound::Excluded(lo), Bound::Included(hi)) => lo >= hi,
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn replaces_and_removes_keys_while_pruning_empty_buckets() {
        let mut index = RangeFilter::default();
        assert_eq!(index.replace(1, 10_i64), None);
        assert_eq!(index.replace(2, 10_i64), None);
        assert_eq!(index.replace(1, 25_i64), Some(10));
        assert_eq!(index.ids_in_range(10..=10), BTreeSet::from([2]));
        assert_eq!(index.remove(2), Some(10));
        assert_eq!(index.remove(2), None);
        assert_eq!(index.len(), 1);
        assert_eq!(index.ids_in_range(10..=10), BTreeSet::new());
    }

    #[test]
    fn inverted_and_empty_bounds_return_empty_without_panicking() {
        let mut index = RangeFilter::default();
        index.replace(1, 50_u64);
        assert_eq!(
            index.ids_in_range((Bound::Included(60), Bound::Included(40))),
            BTreeSet::new()
        );
        assert_eq!(
            index.ids_in_range((Bound::Excluded(50), Bound::Excluded(50))),
            BTreeSet::new()
        );
        assert_eq!(index.ids_in_range(50..50), BTreeSet::new());
        assert_eq!(
            index.ids_in_range((Bound::Excluded(50), Bound::Included(50))),
            BTreeSet::new()
        );
    }

    #[test]
    fn narrows_candidates_without_expanding_scope() {
        let mut index = RangeFilter::default();
        index.replace(1, 10_u64);
        index.replace(2, 20_u64);
        index.replace(3, 30_u64);
        let scope = BTreeSet::from([2, 3, 99]);
        let narrowed = index.narrow(&scope, 10..30);
        assert_eq!(narrowed, BTreeSet::from([2]));
        assert_eq!(index.narrow(&scope, ..), BTreeSet::from([2, 3]));
    }
}
