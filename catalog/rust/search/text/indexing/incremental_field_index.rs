//! Owned multi-field record store with synchronized weighted search and facet filtering.
//!
//! ```rust
//! use app_components::incremental_field_index::IncrementalFieldIndex;
//! use std::num::NonZeroUsize;
//!
//! let mut index = IncrementalFieldIndex::new(&[4, 1]).map_err(|_| "weights")?;
//! index
//!     .replace(1, "doc-1", &["Rust Guide", "ownership"], ["book"])
//!     .map_err(|_| "fields")?;
//! index
//!     .replace(2, "doc-2", &["Notes", "rust tips"], ["article"])
//!     .map_err(|_| "fields")?;
//!
//! let page = index.page("rust", &[vec!["book"]], 0, NonZeroUsize::MIN);
//! assert_eq!(page.total, 1);
//! assert_eq!(page.hits[0].id, 1);
//! assert_eq!(page.hits[0].matched_fields, vec![0]);
//! Ok::<(), &str>(())
//! ```

pub use crate::weighted_field_postings::{FieldIndexError, WeightedFieldHit};
use crate::{
    facet_filter::facet_filter, page_range::page_range,
    weighted_field_postings::WeightedFieldPostings,
};
use std::{
    collections::{BTreeMap, BTreeSet},
    error::Error,
    fmt,
    num::NonZeroUsize,
};

/// Failure returned by [`IncrementalFieldIndex::replace`], keeping the caller's
/// record intact for retry or recovery.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FieldReplaceError<T> {
    /// Original record returned intact without modifying the index.
    pub record: T,
    /// Underlying field-count validation failure.
    pub error: FieldIndexError,
}

impl<T> fmt::Display for FieldReplaceError<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.error.fmt(f)
    }
}

impl<T: fmt::Debug> Error for FieldReplaceError<T> {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        Some(&self.error)
    }
}

/// One zero-based page of weighted, facet-filtered matches.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FieldSearchPage {
    /// Total matching records before pagination.
    pub total: usize,
    /// Hits on the requested page with field attribution.
    pub hits: Vec<WeightedFieldHit>,
}

/// Owns records together with weighted multi-field postings and facet tags.
///
/// Failed updates return the rejected record intact and leave prior record,
/// text and tags untouched.
#[derive(Clone, Debug)]
pub struct IncrementalFieldIndex<T, K> {
    records: BTreeMap<u64, T>,
    postings: WeightedFieldPostings,
    doc_tags: BTreeMap<u64, BTreeSet<K>>,
    facet_map: BTreeMap<K, BTreeSet<u64>>,
}

impl<T, K: Ord> IncrementalFieldIndex<T, K> {
    /// Creates an empty index with one positive weight per text field.
    ///
    /// # Errors
    /// Returns [`FieldIndexError`] if `weights` is empty or contains zero.
    pub fn new(weights: &[u64]) -> Result<Self, FieldIndexError> {
        Ok(Self {
            records: BTreeMap::new(),
            postings: WeightedFieldPostings::new(weights)?,
            doc_tags: BTreeMap::new(),
            facet_map: BTreeMap::new(),
        })
    }

    /// Number of stored records.
    #[must_use]
    pub fn len(&self) -> usize {
        self.records.len()
    }

    /// Returns `true` when no records are stored.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.records.is_empty()
    }

    /// Borrows a live record by stable ID.
    #[must_use]
    pub fn get(&self, id: u64) -> Option<&T> {
        self.records.get(&id)
    }

    /// Atomically replaces a record, its weighted text fields and its facet tags.
    ///
    /// # Errors
    /// Returns [`FieldReplaceError`] carrying `record` intact without mutating
    /// stored state if `texts.len()` does not match the configured field count.
    pub fn replace(
        &mut self,
        id: u64,
        record: T,
        texts: &[&str],
        tags: impl IntoIterator<Item = K>,
    ) -> Result<Option<T>, FieldReplaceError<T>>
    where
        K: Clone,
    {
        if let Err(error) = self.postings.replace(id, texts) {
            return Err(FieldReplaceError { record, error });
        }
        self.clear_tags(id);
        let tag_set: BTreeSet<K> = tags.into_iter().collect();
        for tag in &tag_set {
            self.facet_map.entry(tag.clone()).or_default().insert(id);
        }
        self.doc_tags.insert(id, tag_set);
        Ok(self.records.insert(id, record))
    }

    /// Removes a record, its field postings and its facet memberships.
    pub fn remove(&mut self, id: u64) -> Option<T> {
        self.postings.remove(id);
        self.clear_tags(id);
        self.records.remove(&id)
    }

    /// Searches and filters records, returning one zero-based page of hits.
    /// Blank queries browse matching records in ascending ID order.
    #[must_use]
    pub fn page(
        &self,
        query: &str,
        facet_groups: &[Vec<K>],
        page: usize,
        size: NonZeroUsize,
    ) -> FieldSearchPage {
        let all_hits = if query.trim().is_empty() {
            self.records
                .keys()
                .copied()
                .map(|id| WeightedFieldHit {
                    id,
                    distinct_terms: 0,
                    score: 0,
                    matched_fields: Vec::new(),
                })
                .collect::<Vec<_>>()
        } else {
            self.postings.search(query)
        };
        let candidate_ids: BTreeSet<u64> = all_hits.iter().map(|hit| hit.id).collect();
        let allowed = facet_filter(&candidate_ids, &self.facet_map, facet_groups);
        let filtered: Vec<WeightedFieldHit> = all_hits
            .into_iter()
            .filter(|hit| allowed.contains(&hit.id))
            .collect();
        let total = filtered.len();
        let range = page_range(total, page, size);
        FieldSearchPage {
            total,
            hits: filtered
                .into_iter()
                .skip(range.start)
                .take(range.len())
                .collect(),
        }
    }

    fn clear_tags(&mut self, id: u64) {
        let Some(old_tags) = self.doc_tags.remove(&id) else {
            return;
        };
        for tag in old_tags {
            if let Some(ids) = self.facet_map.get_mut(&tag) {
                ids.remove(&id);
                if ids.is_empty() {
                    self.facet_map.remove(&tag);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn failed_replace_returns_record_intact_and_preserves_existing_state() {
        let mut index = IncrementalFieldIndex::new(&[3, 1]).unwrap();
        assert_eq!(
            index.replace(1, String::from("original"), &["alpha", "beta"], ["keep"]),
            Ok(None)
        );
        let err = index
            .replace(1, String::from("rejected"), &["only-one"], ["bad"])
            .unwrap_err();
        assert_eq!(err.record, "rejected");
        assert_eq!(
            err.error,
            FieldIndexError::FieldCountMismatch {
                expected: 2,
                actual: 1
            }
        );
        assert_eq!(index.get(1).map(String::as_str), Some("original"));
        assert_eq!(
            index
                .page("alpha", &[vec!["keep"]], 0, NonZeroUsize::MIN)
                .total,
            1
        );
        assert_eq!(
            index
                .page("alpha", &[vec!["bad"]], 0, NonZeroUsize::MIN)
                .hits,
            []
        );
    }

    #[test]
    fn combines_weighted_ranking_with_facets_tag_replacement_and_pagination() {
        let mut index = IncrementalFieldIndex::new(&[5, 1]).unwrap();
        index
            .replace(1, "a", &["notes", "rust"], ["rust", "draft"])
            .unwrap();
        index
            .replace(2, "b", &["rust handbook", ""], ["rust", "published"])
            .unwrap();
        index
            .replace(3, "c", &["rust guide", ""], ["python", "published"])
            .unwrap();

        let first = index.page("rust", &[vec!["published", "draft"]], 0, NonZeroUsize::MIN);
        assert_eq!(first.total, 3);
        assert_eq!(first.hits[0].id, 2);
        assert_eq!(first.hits[0].matched_fields, vec![0]);

        let past_end = index.page("rust", &[vec!["published", "draft"]], 9, NonZeroUsize::MIN);
        assert_eq!(past_end.total, 3);
        assert_eq!(past_end.hits, []);

        index
            .replace(1, "a2", &["notes", "rust"], ["rust", "archived"])
            .unwrap();
        assert_eq!(
            index
                .page("rust", &[vec!["draft"]], 0, NonZeroUsize::MIN)
                .total,
            0
        );
        assert_eq!(
            index
                .page("rust", &[vec!["archived"]], 0, NonZeroUsize::MIN)
                .total,
            1
        );
    }

    #[test]
    fn blank_query_browses_by_id_and_remove_clears_tags_and_postings() {
        let mut index = IncrementalFieldIndex::new(&[2, 1]).unwrap();
        index.replace(9, "nine", &["alpha", ""], ["open"]).unwrap();
        index.replace(3, "three", &["beta", ""], ["open"]).unwrap();
        let page = index.page("  ", &[vec!["open"]], 0, NonZeroUsize::MIN);
        assert_eq!(page.total, 2);
        assert_eq!(page.hits[0].id, 3);
        assert_eq!(index.remove(3), Some("three"));
        assert_eq!(index.len(), 1);
        assert_eq!(index.page("beta", &[], 0, NonZeroUsize::MIN).total, 0);
    }
}
