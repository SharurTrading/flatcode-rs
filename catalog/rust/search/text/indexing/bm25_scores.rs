//! Deterministic BM25 relevance scoring with nonnegative Lucene IDF.
//!
//! ```rust
//! use app_components::bm25_scores::bm25_scores;
//! type Bm25Params = app_components::bm25_scores::Bm25Params;
//!
//! let mut index = app_components::bm25_scores::TermPostings::default();
//! index.replace(1, "rust memory safety");
//! index.replace(2, "rust rust rust");
//! index.replace(3, "common common common");
//!
//! let lengths = std::collections::BTreeMap::from([(1, 3), (2, 3), (3, 3)]);
//! let ranked = bm25_scores(&index, &lengths, "rust safety", Bm25Params::STANDARD);
//! assert_eq!(ranked[0].0, 1);
//! ```

use crate::term_locations::term_locations;
pub use crate::term_postings::TermPostings;
use std::{
    collections::{BTreeMap, BTreeSet},
    error::Error,
    fmt,
};

/// Validated tuning parameters for BM25 scoring.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Bm25Params {
    k1_millis: u32,
    b_bps: u16,
}

impl Bm25Params {
    /// Standard BM25 defaults (`k1 = 1.2`, `b = 0.75`).
    pub const STANDARD: Self = Self {
        k1_millis: 1_200,
        b_bps: 7_500,
    };

    /// Creates validated BM25 parameters.
    ///
    /// # Errors
    /// Returns [`Bm25Error::InvalidNormalization`] if `b_bps > 10_000`.
    pub const fn new(k1_millis: u32, b_bps: u16) -> Result<Self, Bm25Error> {
        if b_bps > 10_000 {
            return Err(Bm25Error::InvalidNormalization { b_bps });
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

/// Validation failure returned by [`Bm25Params::new`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bm25Error {
    /// Length normalization strength exceeded `10_000` basis points (`1.0`).
    InvalidNormalization {
        /// Supplied invalid value.
        b_bps: u16,
    },
}

impl fmt::Display for Bm25Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidNormalization { b_bps } => {
                write!(f, "b_bps must be at most 10000, received {b_bps}")
            }
        }
    }
}

impl Error for Bm25Error {}

/// Scores matching documents using BM25 with Lucene nonnegative IDF
/// (`ln(1 + (N - df + 0.5) / (df + 0.5))`) and returns `(doc_id, score_micros)`
/// sorted by score descending, then ascending `doc_id`.
///
/// Repeated query words are counted once. Documents absent from `doc_lengths`
/// are skipped cleanly.
#[must_use]
// Precision loss only occurs past 2^53 docs/tokens; scores are finite and nonnegative before rounding to u64.
#[allow(
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss
)]
pub fn bm25_scores(
    index: &TermPostings,
    doc_lengths: &BTreeMap<u64, usize>,
    query: &str,
    params: Bm25Params,
) -> Vec<(u64, u64)> {
    let total_docs = doc_lengths.len();
    if total_docs == 0 {
        return Vec::new();
    }
    let query_terms: BTreeSet<String> = term_locations(query).into_keys().collect();
    if query_terms.is_empty() {
        return Vec::new();
    }
    let total_len: u128 = doc_lengths
        .values()
        .copied()
        .fold(0_u128, |sum, len| sum.saturating_add(len as u128));
    let avg_dl = (total_len as f64) / (total_docs as f64);
    let k1 = f64::from(params.k1_millis) / 1_000.0;
    let b = f64::from(params.b_bps) / 10_000.0;
    let n = total_docs as f64;

    let mut scores: BTreeMap<u64, f64> = BTreeMap::new();
    for term in &query_terms {
        let Some(postings) = index.counts(term) else {
            continue;
        };
        let df = postings
            .keys()
            .filter(|id| doc_lengths.contains_key(id))
            .count() as f64;
        if df == 0.0 {
            continue;
        }
        let idf = (1.0 + (n - df + 0.5) / (df + 0.5)).ln();
        for (&doc_id, &tf_raw) in postings {
            let Some(&doc_len_raw) = doc_lengths.get(&doc_id) else {
                continue;
            };
            let tf = tf_raw as f64;
            let dl_norm = if avg_dl > 0.0 {
                (doc_len_raw as f64) / avg_dl
            } else {
                1.0
            };
            let denom = tf + k1 * (1.0 - b + b * dl_norm);
            let contrib = if denom > 0.0 {
                idf * (tf * (k1 + 1.0)) / denom
            } else {
                0.0
            };
            let entry = scores.entry(doc_id).or_insert(0.0);
            *entry += contrib;
        }
    }

    let mut ranked: Vec<(u64, u64)> = scores
        .into_iter()
        .map(|(id, score)| {
            let scaled = if score.is_finite() && score > 0.0 {
                (score * 1_000_000.0).round().min(u64::MAX as f64) as u64
            } else {
                0
            };
            (id, scaled)
        })
        .collect();
    ranked.sort_by(|a, b_item| b_item.1.cmp(&a.1).then_with(|| a.0.cmp(&b_item.0)));
    ranked
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_normalization_above_one_hundred_percent() {
        assert_eq!(
            Bm25Params::new(1_200, 10_001),
            Err(Bm25Error::InvalidNormalization { b_bps: 10_001 })
        );
        let full = Bm25Params::new(0, 10_000).unwrap();
        assert_eq!(full.k1_millis(), 0);
        assert_eq!(full.b_bps(), 10_000);
    }

    #[test]
    fn rare_terms_outrank_frequent_terms_and_ties_break_by_id() {
        let mut index = TermPostings::default();
        index.replace(1, "common alpha");
        index.replace(2, "common rare");
        index.replace(3, "common other");
        index.replace(4, "common alpha");
        let lengths = BTreeMap::from([(1, 2), (2, 2), (3, 2), (4, 2)]);
        let ranked = bm25_scores(&index, &lengths, "common rare common", Bm25Params::STANDARD);
        assert_eq!(ranked[0].0, 2);
        assert!(ranked[0].1 > ranked[1].1);
        assert_eq!(
            ranked[1..].iter().map(|(id, _)| *id).collect::<Vec<_>>(),
            vec![1, 3, 4]
        );
        assert_eq!(ranked[1].1, ranked[2].1);
        assert_eq!(ranked[2].1, ranked[3].1);
    }

    #[test]
    fn shorter_documents_outrank_longer_documents_with_same_term_frequency() {
        let mut index = TermPostings::default();
        index.replace(1, "rust a b c d e f g h i");
        index.replace(2, "rust a");
        let lengths = BTreeMap::from([(1, 10), (2, 2)]);
        let ranked = bm25_scores(&index, &lengths, "rust", Bm25Params::STANDARD);
        assert_eq!(
            ranked.iter().map(|(id, _)| *id).collect::<Vec<_>>(),
            vec![2, 1]
        );
        assert!(ranked[0].1 > ranked[1].1);
    }

    #[test]
    fn zero_k1_or_zero_b_saturates_or_ignores_length_cleanly() {
        let mut index = TermPostings::default();
        index.replace(1, "rust a b c d");
        index.replace(2, "rust");
        let lengths = BTreeMap::from([(1, 5), (2, 1)]);
        let no_norm = Bm25Params::new(1_200, 0).unwrap();
        let ranked = bm25_scores(&index, &lengths, "rust", no_norm);
        assert_eq!(ranked[0].1, ranked[1].1);
        assert_eq!(
            ranked.iter().map(|(id, _)| *id).collect::<Vec<_>>(),
            vec![1, 2]
        );

        let zero_k1 = Bm25Params::new(0, 10_000).unwrap();
        let saturated = bm25_scores(&index, &lengths, "rust", zero_k1);
        assert_eq!(saturated[0].1, saturated[1].1);
    }

    #[test]
    fn skips_docs_missing_from_lengths_and_handles_zero_lengths() {
        let mut index = TermPostings::default();
        index.replace(10, "unique");
        index.replace(20, "unique");
        let lengths = BTreeMap::from([(10, 0)]);
        let ranked = bm25_scores(&index, &lengths, "unique", Bm25Params::STANDARD);
        assert_eq!(ranked.len(), 1);
        assert_eq!(ranked[0].0, 10);
        assert!(ranked[0].1 > 0);
        assert_eq!(
            bm25_scores(&index, &lengths, "  ", Bm25Params::STANDARD),
            []
        );
        assert_eq!(
            bm25_scores(&index, &BTreeMap::new(), "unique", Bm25Params::STANDARD),
            []
        );
    }
}
