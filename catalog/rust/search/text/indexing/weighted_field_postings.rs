//! Updatable multi-field inverted index with per-field weights and hit attribution.
//!
//! ```rust
//! use app_components::weighted_field_postings::WeightedFieldPostings;
//!
//! let mut index = WeightedFieldPostings::new(&[3, 1]).map_err(|_| "weights")?;
//! index
//!     .replace(1, &["rust guide", "systems programming"])
//!     .map_err(|_| "fields")?;
//! index
//!     .replace(2, &["notes", "rust guide"])
//!     .map_err(|_| "fields")?;
//!
//! let hits = index.search("rust");
//! assert_eq!(hits[0].id, 1);
//! assert_eq!(hits[0].matched_fields, vec![0]);
//! assert_eq!(hits[1].id, 2);
//! assert_eq!(hits[1].matched_fields, vec![1]);
//! Ok::<(), &str>(())
//! ```

use crate::term_locations::term_locations;
use std::{
    collections::{BTreeMap, BTreeSet},
    error::Error,
    fmt,
};

/// Errors produced when configuring or updating [`WeightedFieldPostings`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FieldIndexError {
    /// At least one field weight must be supplied.
    EmptyFields,
    /// Every field weight must be positive so matches affect ranking.
    ZeroWeight {
        /// Zero-based index of the invalid field.
        field: usize,
    },
    /// Supplied document fields do not match the configured field count.
    FieldCountMismatch {
        /// Configured field count.
        expected: usize,
        /// Supplied field count.
        actual: usize,
    },
}

impl fmt::Display for FieldIndexError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyFields => write!(f, "at least one field weight is required"),
            Self::ZeroWeight { field } => write!(f, "field {field} weight must be positive"),
            Self::FieldCountMismatch { expected, actual } => {
                write!(f, "expected {expected} fields, received {actual}")
            }
        }
    }
}

impl Error for FieldIndexError {}

/// A ranked match explaining total score and which fields matched.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WeightedFieldHit {
    /// Matched document identifier.
    pub id: u64,
    /// Distinct query terms matched in at least one field.
    pub distinct_terms: usize,
    /// Sum of `field_weight * term_occurrences` across matched terms (saturating).
    pub score: u64,
    /// Sorted unique zero-based field indexes that matched at least one query term.
    pub matched_fields: Vec<usize>,
}

/// Owned bidirectional multi-field inverted index.
///
/// Each document has a fixed number of weighted text fields. Replacing a
/// document removes its prior terms across every field before inserting the
/// new text. Matches never cross field boundaries.
#[derive(Clone, Debug)]
pub struct WeightedFieldPostings {
    weights: Vec<u64>,
    docs: BTreeMap<u64, Vec<BTreeSet<String>>>,
    fields: Vec<BTreeMap<String, BTreeMap<u64, usize>>>,
}

impl WeightedFieldPostings {
    /// Creates an empty index with one positive weight per field.
    ///
    /// # Errors
    /// Returns [`FieldIndexError::EmptyFields`] if `weights` is empty or
    /// [`FieldIndexError::ZeroWeight`] if any entry is zero.
    pub fn new(weights: &[u64]) -> Result<Self, FieldIndexError> {
        if weights.is_empty() {
            return Err(FieldIndexError::EmptyFields);
        }
        for (field, &weight) in weights.iter().enumerate() {
            if weight == 0 {
                return Err(FieldIndexError::ZeroWeight { field });
            }
        }
        Ok(Self {
            weights: weights.to_vec(),
            docs: BTreeMap::new(),
            fields: vec![BTreeMap::new(); weights.len()],
        })
    }

    /// Number of configured fields.
    #[must_use]
    pub fn field_count(&self) -> usize {
        self.weights.len()
    }

    /// Number of live indexed documents.
    #[must_use]
    pub fn len(&self) -> usize {
        self.docs.len()
    }

    /// Returns `true` when no documents are indexed.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.docs.is_empty()
    }

    /// Live document IDs in ascending order.
    #[must_use]
    pub fn doc_ids(&self) -> Vec<u64> {
        self.docs.keys().copied().collect()
    }

    /// Inserts or replaces a document across all fields atomically.
    ///
    /// # Errors
    /// Returns [`FieldIndexError::FieldCountMismatch`] without modifying
    /// existing postings if `texts.len() != self.field_count()`.
    pub fn replace(&mut self, id: u64, texts: &[&str]) -> Result<(), FieldIndexError> {
        if texts.len() != self.weights.len() {
            return Err(FieldIndexError::FieldCountMismatch {
                expected: self.weights.len(),
                actual: texts.len(),
            });
        }
        self.remove(id);
        let mut doc_terms = Vec::with_capacity(self.weights.len());
        for (field_idx, text) in texts.iter().enumerate() {
            let mut terms = BTreeSet::new();
            let postings = &mut self.fields[field_idx];
            for (word, spans) in term_locations(text) {
                postings
                    .entry(word.clone())
                    .or_default()
                    .insert(id, spans.len());
                terms.insert(word);
            }
            doc_terms.push(terms);
        }
        self.docs.insert(id, doc_terms);
        Ok(())
    }

    /// Removes a document and prunes empty postings. Returns `true` if present.
    pub fn remove(&mut self, id: u64) -> bool {
        let Some(doc_terms) = self.docs.remove(&id) else {
            return false;
        };
        for (field_idx, terms) in doc_terms.into_iter().enumerate() {
            let postings = &mut self.fields[field_idx];
            for word in terms {
                if let Some(counts) = postings.get_mut(&word) {
                    counts.remove(&id);
                    if counts.is_empty() {
                        postings.remove(&word);
                    }
                }
            }
        }
        true
    }

    /// Searches any distinct query word across all fields, ordered by distinct
    /// matched words descending, weighted score descending, and ascending ID.
    #[must_use]
    pub fn search(&self, query: &str) -> Vec<WeightedFieldHit> {
        let query_terms: BTreeSet<String> = term_locations(query).into_keys().collect();
        if query_terms.is_empty() {
            return Vec::new();
        }
        let mut acc: BTreeMap<u64, (BTreeSet<&str>, u64, BTreeSet<usize>)> = BTreeMap::new();
        for term in &query_terms {
            for (field_idx, postings) in self.fields.iter().enumerate() {
                let Some(counts) = postings.get(term.as_str()) else {
                    continue;
                };
                let weight = self.weights[field_idx];
                for (&doc_id, &count) in counts {
                    let entry = acc.entry(doc_id).or_default();
                    entry.0.insert(term.as_str());
                    let hit_weight = weight.saturating_mul(count as u64);
                    entry.1 = entry.1.saturating_add(hit_weight);
                    entry.2.insert(field_idx);
                }
            }
        }
        let mut hits: Vec<WeightedFieldHit> = acc
            .into_iter()
            .map(|(id, (terms, score, fields))| WeightedFieldHit {
                id,
                distinct_terms: terms.len(),
                score,
                matched_fields: fields.into_iter().collect(),
            })
            .collect();
        hits.sort_by(|a, b| {
            b.distinct_terms
                .cmp(&a.distinct_terms)
                .then_with(|| b.score.cmp(&a.score))
                .then_with(|| a.id.cmp(&b.id))
        });
        hits
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_empty_or_zero_field_weights() {
        assert_eq!(
            WeightedFieldPostings::new(&[]).unwrap_err(),
            FieldIndexError::EmptyFields
        );
        assert_eq!(
            WeightedFieldPostings::new(&[2, 0, 1]).unwrap_err(),
            FieldIndexError::ZeroWeight { field: 1 }
        );
    }

    #[test]
    fn mismatched_field_count_preserves_existing_document() {
        let mut index = WeightedFieldPostings::new(&[3, 1]).unwrap();
        index.replace(7, &["alpha", "beta"]).unwrap();
        assert_eq!(
            index.replace(7, &["only one"]),
            Err(FieldIndexError::FieldCountMismatch {
                expected: 2,
                actual: 1
            })
        );
        let hits = index.search("alpha");
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].id, 7);
        assert_eq!(hits[0].matched_fields, vec![0]);
    }

    #[test]
    fn ranks_title_matches_above_body_and_breaks_ties_by_ascending_id() {
        let mut index = WeightedFieldPostings::new(&[4, 1]).unwrap();
        index
            .replace(10, &["invoice ledger", "monthly summary"])
            .unwrap();
        index
            .replace(20, &["monthly report", "invoice invoice"])
            .unwrap();
        index.replace(30, &["other", "invoice"]).unwrap();
        index.replace(5, &["other", "invoice"]).unwrap();
        let hits = index.search("invoice");
        assert_eq!(
            hits.iter().map(|hit| hit.id).collect::<Vec<_>>(),
            vec![10, 20, 5, 30]
        );
        assert_eq!(hits[0].score, 4);
        assert_eq!(hits[0].matched_fields, vec![0]);
        assert_eq!(hits[1].score, 2);
        assert_eq!(hits[1].matched_fields, vec![1]);
    }

    #[test]
    fn distinct_term_coverage_outranks_repeated_single_term() {
        let mut index = WeightedFieldPostings::new(&[3, 1]).unwrap();
        index.replace(1, &["alpha", "beta"]).unwrap();
        index.replace(2, &["alpha alpha alpha", ""]).unwrap();
        let hits = index.search("alpha beta alpha");
        assert_eq!(hits[0].id, 1);
        assert_eq!(hits[0].distinct_terms, 2);
        assert_eq!(hits[0].matched_fields, vec![0, 1]);
        assert_eq!(hits[1].id, 2);
        assert_eq!(hits[1].distinct_terms, 1);
        assert_eq!(hits[1].score, 9);
    }

    #[test]
    fn replacing_and_removing_documents_clears_old_field_postings() {
        let mut index = WeightedFieldPostings::new(&[2, 1]).unwrap();
        index.replace(1, &["old", "stale"]).unwrap();
        index.replace(1, &["fresh", ""]).unwrap();
        assert_eq!(index.search("old"), []);
        assert_eq!(index.search("stale"), []);
        assert_eq!(index.search("fresh")[0].id, 1);
        assert!(index.remove(1));
        assert!(!index.remove(1));
        assert!(index.is_empty());
        assert_eq!(index.search("fresh"), []);
        assert_eq!(index.search("   "), []);
    }
}
