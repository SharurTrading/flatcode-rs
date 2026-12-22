//! Posting and vocabulary health analyzer for inverted term indexes.
//!
//! ```rust
//! use app_components::index_compaction_stats::index_compaction_stats;
//! let analyze_term_frequencies =
//!     app_components::index_compaction_stats::analyze_term_frequencies;
//!
//! let mut index = app_components::index_compaction_stats::TermPostings::default();
//! index.replace(1, "rust memory");
//! index.replace(2, "rust speed");
//!
//! let stats = index_compaction_stats(&index, "", 2);
//! assert_eq!(stats.total_postings, 4);
//! assert_eq!(stats.unique_terms, 3);
//! assert_eq!(stats.singleton_count, 2);
//! assert_eq!(stats.max_posting_len, 2);
//! assert_eq!(stats.top_terms[0], ("rust".to_owned(), 2));
//!
//! let raw = analyze_term_frequencies([("alpha", 3), ("beta", 1)], 1);
//! assert_eq!(raw.top_terms, vec![("alpha".to_owned(), 3)]);
//! ```

pub use crate::term_postings::TermPostings;
use std::collections::BTreeMap;

/// Summary statistics describing posting list density and vocabulary skew.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CompactionStats {
    /// Sum of document frequencies across all nonempty terms (saturating).
    pub total_postings: u64,
    /// Number of distinct terms with nonzero document frequency.
    pub unique_terms: usize,
    /// Number of terms appearing in exactly one document.
    pub singleton_count: usize,
    /// Largest document frequency among observed terms, or `0` when empty.
    pub max_posting_len: usize,
    /// Up to `top_k` terms sorted by document frequency descending, then lexically ascending.
    pub top_terms: Vec<(String, usize)>,
}

/// Computes posting and vocabulary health statistics from caller-supplied
/// `(term, doc_freq)` entries.
///
/// Duplicate term entries are summed (saturating). Terms whose combined
/// document frequency is zero are ignored.
#[must_use]
pub fn analyze_term_frequencies<'a>(
    entries: impl IntoIterator<Item = (&'a str, usize)>,
    top_k: usize,
) -> CompactionStats {
    let mut merged: BTreeMap<&'a str, usize> = BTreeMap::new();
    for (term, doc_freq) in entries {
        if doc_freq == 0 {
            continue;
        }
        let slot = merged.entry(term).or_insert(0);
        *slot = slot.saturating_add(doc_freq);
    }

    let mut total_postings: u64 = 0;
    let mut singleton_count: usize = 0;
    let mut max_posting_len: usize = 0;
    for &freq in merged.values() {
        let freq_u64 = u64::try_from(freq).unwrap_or(u64::MAX);
        total_postings = total_postings.saturating_add(freq_u64);
        if freq == 1 {
            singleton_count = singleton_count.saturating_add(1);
        }
        max_posting_len = max_posting_len.max(freq);
    }

    let unique_terms = merged.len();
    let top_terms = if top_k == 0 {
        Vec::new()
    } else {
        let mut ranked: Vec<(String, usize)> = merged
            .into_iter()
            .map(|(term, freq)| (term.to_owned(), freq))
            .collect();
        ranked.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        ranked.truncate(top_k);
        ranked
    };

    CompactionStats {
        total_postings,
        unique_terms,
        singleton_count,
        max_posting_len,
        top_terms,
    }
}

/// Computes posting and vocabulary health statistics over terms in `index`
/// matching `prefix` (pass `""` to inspect the full vocabulary).
#[must_use]
pub fn index_compaction_stats(index: &TermPostings, prefix: &str, top_k: usize) -> CompactionStats {
    analyze_term_frequencies(
        index
            .prefix(prefix)
            .map(|(term, counts)| (term, counts.len())),
        top_k,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn analyzes_full_and_prefixed_term_postings_with_lexical_ties() {
        let mut index = TermPostings::default();
        index.replace(1, "pay invoice alpha");
        index.replace(2, "pay payout beta");
        index.replace(3, "payment invoice");

        let all = index_compaction_stats(&index, "", 3);
        assert_eq!(all.total_postings, 8);
        assert_eq!(all.unique_terms, 6);
        assert_eq!(all.singleton_count, 4);
        assert_eq!(all.max_posting_len, 2);
        assert_eq!(
            all.top_terms,
            vec![
                ("invoice".to_owned(), 2),
                ("pay".to_owned(), 2),
                ("alpha".to_owned(), 1),
            ]
        );

        let prefixed = index_compaction_stats(&index, "pay", 10);
        assert_eq!(prefixed.total_postings, 4);
        assert_eq!(prefixed.unique_terms, 3);
        assert_eq!(prefixed.singleton_count, 2);
        assert_eq!(prefixed.max_posting_len, 2);
        assert_eq!(
            prefixed.top_terms,
            vec![
                ("pay".to_owned(), 2),
                ("payment".to_owned(), 1),
                ("payout".to_owned(), 1),
            ]
        );
    }

    #[test]
    fn merges_duplicate_entries_skips_zero_and_handles_empty_input() {
        let stats =
            analyze_term_frequencies([("rust", 2), ("rust", 3), ("dead", 0), ("solo", 1)], 2);
        assert_eq!(stats.total_postings, 6);
        assert_eq!(stats.unique_terms, 2);
        assert_eq!(stats.singleton_count, 1);
        assert_eq!(stats.max_posting_len, 5);
        assert_eq!(
            stats.top_terms,
            vec![("rust".to_owned(), 5), ("solo".to_owned(), 1)]
        );

        let zero_k = analyze_term_frequencies([("rust", 2)], 0);
        assert_eq!(zero_k.unique_terms, 1);
        assert_eq!(zero_k.top_terms, []);

        let empty = analyze_term_frequencies([], 5);
        assert_eq!(
            empty,
            CompactionStats {
                total_postings: 0,
                unique_terms: 0,
                singleton_count: 0,
                max_posting_len: 0,
                top_terms: Vec::new(),
            }
        );
    }
}
