//! Owned updatable multi-field BM25 index with per-field weights and Lucene IDF.
//!
//! ```rust
//! use app_components::field_bm25_index::FieldBm25Index;
//! type FieldBm25Params = app_components::field_bm25_index::FieldBm25Params;
//!
//! let mut index =
//!     FieldBm25Index::new(&[3, 1], FieldBm25Params::STANDARD).map_err(|_| "params")?;
//! index
//!     .replace(1, &["rust safety", "systems guide"])
//!     .map_err(|_| "fields")?;
//! index
//!     .replace(2, &["notes", "rust guide"])
//!     .map_err(|_| "fields")?;
//!
//! let hits = index.search("rust");
//! assert_eq!(hits[0].0, 1);
//! assert_eq!(hits[0].2, vec![0]);
//! assert_eq!(hits[1].0, 2);
//! assert_eq!(hits[1].2, vec![1]);
//! Ok::<(), &str>(())
//! ```

use crate::term_locations::term_locations;
use std::{
    collections::{BTreeMap, BTreeSet},
    error::Error,
    fmt,
};

/// Validated tuning parameters for [`FieldBm25Index`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FieldBm25Params {
    k1_millis: u32,
    b_bps: u16,
}

impl FieldBm25Params {
    /// Standard BM25 defaults (`k1 = 1.2`, `b = 0.75`).
    pub const STANDARD: Self = Self {
        k1_millis: 1_200,
        b_bps: 7_500,
    };

    /// Creates validated BM25 parameters.
    ///
    /// # Errors
    /// Returns [`FieldBm25Error::InvalidNormalization`] if `b_bps > 10_000`.
    pub const fn new(k1_millis: u32, b_bps: u16) -> Result<Self, FieldBm25Error> {
        if b_bps > 10_000 {
            return Err(FieldBm25Error::InvalidNormalization { b_bps });
        }
        Ok(Self { k1_millis, b_bps })
    }

    /// Term-frequency saturation parameter scaled by 1,000.
    #[must_use]
    pub const fn k1_millis(self) -> u32 {
        self.k1_millis
    }

    /// Length normalization strength in basis points (`0..=10_000`).
    #[must_use]
    pub const fn b_bps(self) -> u16 {
        self.b_bps
    }
}

/// Errors produced when configuring or updating [`FieldBm25Index`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FieldBm25Error {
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
    /// Length normalization strength exceeded `10_000` basis points (`1.0`).
    InvalidNormalization {
        /// Supplied invalid value.
        b_bps: u16,
    },
}

impl fmt::Display for FieldBm25Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyFields => write!(f, "at least one field weight is required"),
            Self::ZeroWeight { field } => write!(f, "field {field} weight must be positive"),
            Self::FieldCountMismatch { expected, actual } => {
                write!(f, "expected {expected} fields, received {actual}")
            }
            Self::InvalidNormalization { b_bps } => {
                write!(f, "b_bps must be at most 10000, received {b_bps}")
            }
        }
    }
}

impl Error for FieldBm25Error {}

#[derive(Clone, Debug, Default)]
struct FieldState {
    total_len: u128,
    doc_lengths: BTreeMap<u64, usize>,
    postings: BTreeMap<String, BTreeMap<u64, usize>>,
}

/// Owned updatable multi-field BM25 index tracking per-field document lengths.
///
/// Each field is scored with nonnegative Lucene IDF
/// (`ln(1 + (N - df + 0.5) / (df + 0.5))`) multiplied by its configured weight,
/// then summed across fields and scaled to integer micro-units.
#[derive(Clone, Debug)]
pub struct FieldBm25Index {
    weights: Vec<u64>,
    params: FieldBm25Params,
    docs: BTreeMap<u64, Vec<BTreeSet<String>>>,
    fields: Vec<FieldState>,
}

impl FieldBm25Index {
    /// Creates an empty multi-field BM25 index with positive field weights.
    ///
    /// # Errors
    /// Returns [`FieldBm25Error::EmptyFields`] if `weights` is empty or
    /// [`FieldBm25Error::ZeroWeight`] if any weight is zero.
    pub fn new(weights: &[u64], params: FieldBm25Params) -> Result<Self, FieldBm25Error> {
        if weights.is_empty() {
            return Err(FieldBm25Error::EmptyFields);
        }
        for (field, &weight) in weights.iter().enumerate() {
            if weight == 0 {
                return Err(FieldBm25Error::ZeroWeight { field });
            }
        }
        Ok(Self {
            weights: weights.to_vec(),
            params,
            docs: BTreeMap::new(),
            fields: vec![FieldState::default(); weights.len()],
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

    /// Returns the tracked token count for `id` in `field`, if both exist.
    #[must_use]
    pub fn doc_length(&self, id: u64, field: usize) -> Option<usize> {
        self.fields.get(field)?.doc_lengths.get(&id).copied()
    }

    /// Inserts or replaces a document across all fields atomically.
    ///
    /// # Errors
    /// Returns [`FieldBm25Error::FieldCountMismatch`] without modifying existing
    /// postings if `texts.len() != self.field_count()`.
    pub fn replace(&mut self, id: u64, texts: &[&str]) -> Result<(), FieldBm25Error> {
        if texts.len() != self.weights.len() {
            return Err(FieldBm25Error::FieldCountMismatch {
                expected: self.weights.len(),
                actual: texts.len(),
            });
        }
        self.remove(id);
        let mut doc_terms = Vec::with_capacity(self.weights.len());
        for (field_idx, text) in texts.iter().enumerate() {
            let state = &mut self.fields[field_idx];
            let mut terms = BTreeSet::new();
            let mut field_len: usize = 0;
            for (word, spans) in term_locations(text) {
                let count = spans.len();
                field_len = field_len.saturating_add(count);
                state
                    .postings
                    .entry(word.clone())
                    .or_default()
                    .insert(id, count);
                terms.insert(word);
            }
            state.doc_lengths.insert(id, field_len);
            let len_u128 = u64::try_from(field_len).unwrap_or(u64::MAX);
            state.total_len = state.total_len.saturating_add(u128::from(len_u128));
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
            let state = &mut self.fields[field_idx];
            if let Some(prev_len) = state.doc_lengths.remove(&id) {
                let len_u128 = u64::try_from(prev_len).unwrap_or(u64::MAX);
                state.total_len = state.total_len.saturating_sub(u128::from(len_u128));
            }
            for word in terms {
                if let Some(counts) = state.postings.get_mut(&word) {
                    counts.remove(&id);
                    if counts.is_empty() {
                        state.postings.remove(&word);
                    }
                }
            }
        }
        true
    }

    /// Searches distinct query words across all fields and returns
    /// `(doc_id, score_micros, matched_fields)` sorted by score descending,
    /// then ascending `doc_id`. `matched_fields` is sorted and deduplicated.
    #[must_use]
    pub fn search(&self, query: &str) -> Vec<(u64, u64, Vec<usize>)> {
        let total_docs = self.docs.len();
        if total_docs == 0 {
            return Vec::new();
        }
        let query_terms: BTreeSet<String> = term_locations(query).into_keys().collect();
        if query_terms.is_empty() {
            return Vec::new();
        }
        let mut acc: BTreeMap<u64, (f64, BTreeSet<usize>)> = BTreeMap::new();
        for (field_idx, state) in self.fields.iter().enumerate() {
            score_field(
                state,
                field_idx,
                self.weights[field_idx],
                total_docs,
                &query_terms,
                self.params,
                &mut acc,
            );
        }
        let mut ranked: Vec<(u64, u64, Vec<usize>)> = acc
            .into_iter()
            .map(|(id, (score, matched))| {
                (id, scale_score_micros(score), matched.into_iter().collect())
            })
            .collect();
        ranked.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        ranked
    }
}

// Precision loss only occurs past 2^53 docs/tokens; inputs are nonnegative counts.
#[allow(clippy::cast_precision_loss)]
fn score_field(
    state: &FieldState,
    field_idx: usize,
    weight_raw: u64,
    total_docs: usize,
    query_terms: &BTreeSet<String>,
    params: FieldBm25Params,
    acc: &mut BTreeMap<u64, (f64, BTreeSet<usize>)>,
) {
    let n = total_docs as f64;
    let avg_dl = (state.total_len as f64) / n;
    let k1 = f64::from(params.k1_millis()) / 1_000.0;
    let b = f64::from(params.b_bps()) / 10_000.0;
    let weight = weight_raw as f64;

    for term in query_terms {
        let Some(postings) = state.postings.get(term.as_str()) else {
            continue;
        };
        let df = postings.len() as f64;
        if df == 0.0 {
            continue;
        }
        let idf = (1.0 + (n - df + 0.5) / (df + 0.5)).ln();
        for (&doc_id, &tf_raw) in postings {
            let doc_len_raw = state.doc_lengths.get(&doc_id).copied().unwrap_or(0);
            let tf = tf_raw as f64;
            let dl_norm = if avg_dl > 0.0 {
                (doc_len_raw as f64) / avg_dl
            } else {
                1.0
            };
            let denom = tf + k1 * (1.0 - b + b * dl_norm);
            let contrib = if denom > 0.0 {
                weight * idf * (tf * (k1 + 1.0)) / denom
            } else {
                0.0
            };
            let entry = acc.entry(doc_id).or_default();
            entry.0 += contrib;
            entry.1.insert(field_idx);
        }
    }
}

// Clamped to [0.0, u64::MAX as f64] before rounding to u64.
#[allow(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss
)]
fn scale_score_micros(score: f64) -> u64 {
    if score.is_finite() && score > 0.0 {
        (score * 1_000_000.0).round().min(u64::MAX as f64) as u64
    } else {
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_invalid_weights_and_normalization_bounds() {
        assert_eq!(
            FieldBm25Params::new(1_200, 10_001),
            Err(FieldBm25Error::InvalidNormalization { b_bps: 10_001 })
        );
        assert_eq!(
            FieldBm25Index::new(&[], FieldBm25Params::STANDARD).err(),
            Some(FieldBm25Error::EmptyFields)
        );
        assert_eq!(
            FieldBm25Index::new(&[2, 0], FieldBm25Params::STANDARD).err(),
            Some(FieldBm25Error::ZeroWeight { field: 1 })
        );
    }

    #[test]
    fn field_mismatch_preserves_existing_document_and_lengths() {
        let mut index = FieldBm25Index::new(&[3, 1], FieldBm25Params::STANDARD).unwrap();
        index.replace(7, &["alpha beta", "gamma"]).unwrap();
        assert_eq!(
            index.replace(7, &["only one"]),
            Err(FieldBm25Error::FieldCountMismatch {
                expected: 2,
                actual: 1
            })
        );
        assert_eq!(index.doc_length(7, 0), Some(2));
        assert_eq!(index.doc_length(7, 1), Some(1));
        assert_eq!(index.doc_length(7, 2), None);
        let hits = index.search("alpha");
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].0, 7);
        assert_eq!(hits[0].2, vec![0]);
    }

    #[test]
    fn boosts_higher_weight_fields_and_reports_matched_fields() {
        let mut index = FieldBm25Index::new(&[4, 1], FieldBm25Params::STANDARD).unwrap();
        index.replace(10, &["invoice ledger", "summary"]).unwrap();
        index.replace(20, &["summary", "invoice ledger"]).unwrap();
        index.replace(30, &["invoice", "invoice"]).unwrap();
        let hits = index.search("invoice invoice");
        assert_eq!(hits[0].0, 30);
        assert_eq!(hits[0].2, vec![0, 1]);
        assert_eq!(hits[1].0, 10);
        assert_eq!(hits[1].2, vec![0]);
        assert_eq!(hits[2].0, 20);
        assert_eq!(hits[2].2, vec![1]);
        assert!(hits[0].1 > hits[1].1);
        assert!(hits[1].1 > hits[2].1);
    }

    #[test]
    fn prefers_shorter_fields_and_breaks_ties_by_ascending_id() {
        let mut index = FieldBm25Index::new(&[2, 1], FieldBm25Params::STANDARD).unwrap();
        index
            .replace(1, &["rust a b c d e f g h i", "note"])
            .unwrap();
        index.replace(2, &["rust a", "note"]).unwrap();
        index.replace(9, &["other", "rust"]).unwrap();
        index.replace(4, &["other", "rust"]).unwrap();
        let hits = index.search("rust");
        assert_eq!(hits[0].0, 2);
        assert_eq!(hits[1].0, 1);
        assert!(hits[0].1 > hits[1].1);
        assert_eq!(hits[2].0, 4);
        assert_eq!(hits[3].0, 9);
        assert_eq!(hits[2].1, hits[3].1);
    }

    #[test]
    fn replaces_removes_and_handles_empty_or_unicode_queries() {
        let mut index = FieldBm25Index::new(&[1, 1], FieldBm25Params::STANDARD).unwrap();
        index.replace(1, &["Café", ""]).unwrap();
        assert_eq!(index.search("café").len(), 1);
        index.replace(1, &["tea", ""]).unwrap();
        assert_eq!(index.search("café"), []);
        assert_eq!(index.search("   "), []);
        assert_eq!(index.search("tea")[0].0, 1);
        assert!(index.remove(1));
        assert!(!index.remove(1));
        assert_eq!(index.len(), 0);
        assert_eq!(index.doc_length(1, 0), None);
        assert_eq!(index.search("tea"), []);
    }
}
