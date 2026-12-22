//! Combined prefix-trie and fuzzy-fallback query suggestion ranker.
//!
//! ```rust
//! use app_components::query_suggestion_ranker::QuerySuggestionRanker;
//!
//! let mut ranker = QuerySuggestionRanker::default();
//! ranker.insert("billing/invoices", 40);
//! ranker.insert("billing/items", 90);
//! ranker.insert("billings/audit", 10);
//!
//! let hits = ranker.suggest("billng/invoices", 1, 3);
//! assert_eq!(hits[0].term, "billing/invoices");
//! assert_eq!(
//!     hits[0].kind,
//!     app_components::query_suggestion_ranker::SuggestionKind::Fuzzy
//! );
//!
//! let exact = ranker.suggest("billing/", 1, 2);
//! assert_eq!(exact[0].term, "billing/items");
//! assert_eq!(
//!     exact[0].kind,
//!     app_components::query_suggestion_ranker::SuggestionKind::Prefix
//! );
//! assert_eq!(exact[1].term, "billing/invoices");
//! ```

use crate::{fuzzy_term_match::fuzzy_rank_terms, prefix_trie::PrefixTrie};
use std::collections::{BTreeMap, BTreeSet};

/// Match tier distinguishing exact prefix matches from typo-tolerant fallbacks.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SuggestionKind {
    /// Term starts with the query (case-insensitive Unicode lowercase).
    Prefix,
    /// Term matched via bounded optimal string alignment fallback.
    Fuzzy,
}

/// Ranked suggestion emitted by [`QuerySuggestionRanker::suggest`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct QuerySuggestion<'a> {
    /// Original term text with caller casing preserved.
    pub term: &'a str,
    /// Whether the suggestion came from prefix completion or fuzzy fallback.
    pub kind: SuggestionKind,
    /// Caller-supplied popularity weight.
    pub popularity: u64,
    /// Edit distance (`0` for prefix matches; `>= 0` for fuzzy matches).
    pub distance: usize,
}

/// Updatable suggestion index combining [`PrefixTrie`] completion with
/// [`fuzzy_rank_terms`] fallback and popularity-aware deterministic ranking.
///
/// Exact prefix matches always precede fuzzy fallback matches. Fuzzy fallback
/// compares the query with whole terms when prefix matches do not fill `limit`.
/// It skips terms already returned in the prefix tier.
#[derive(Clone, Debug, Default)]
pub struct QuerySuggestionRanker {
    entries: BTreeMap<String, u64>,
    trie: PrefixTrie<BTreeSet<String>>,
}

impl QuerySuggestionRanker {
    /// Number of distinct terms stored.
    #[must_use]
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Returns `true` when no terms are stored.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// Inserts or updates `term` with `popularity`, returning the prior weight.
    pub fn insert(&mut self, term: &str, popularity: u64) -> Option<u64> {
        let previous = self.entries.insert(term.to_owned(), popularity);
        let key = term.to_lowercase();
        let mut bucket = self.trie.remove(&key).unwrap_or_default();
        bucket.insert(term.to_owned());
        self.trie.insert(&key, bucket);
        previous
    }

    /// Returns the stored popularity weight for exact `term`.
    #[must_use]
    pub fn get(&self, term: &str) -> Option<u64> {
        self.entries.get(term).copied()
    }

    /// Removes exact `term`, pruning empty lowercase buckets from the trie.
    pub fn remove(&mut self, term: &str) -> Option<u64> {
        let previous = self.entries.remove(term)?;
        let key = term.to_lowercase();
        if let Some(mut bucket) = self.trie.remove(&key) {
            bucket.remove(term);
            if !bucket.is_empty() {
                self.trie.insert(&key, bucket);
            }
        }
        Some(previous)
    }

    /// Returns up to `limit` suggestions for `query`.
    ///
    /// Prefix matches are ranked by popularity descending, Unicode scalar
    /// length ascending, then lexical order. If fewer than `limit` prefix
    /// matches exist and `max_distance > 0`, fuzzy fallback candidates fill
    /// remaining slots ranked by edit distance ascending, popularity
    /// descending, scalar length ascending, then lexical order.
    #[must_use]
    pub fn suggest<'a>(
        &'a self,
        query: &str,
        max_distance: usize,
        limit: usize,
    ) -> Vec<QuerySuggestion<'a>> {
        if limit == 0 || self.entries.is_empty() {
            return Vec::new();
        }
        let query_lower = query.to_lowercase();
        let mut prefix_hits = Vec::new();
        let mut seen: BTreeSet<&'a str> = BTreeSet::new();

        // Scan every matching lowercase bucket so high-popularity late keys are not dropped.
        for (_, bucket) in self.trie.complete(&query_lower, self.trie.len()) {
            for term in bucket {
                if let Some((stored, &popularity)) = self.entries.get_key_value(term.as_str()) {
                    seen.insert(stored.as_str());
                    prefix_hits.push(QuerySuggestion {
                        term: stored.as_str(),
                        kind: SuggestionKind::Prefix,
                        popularity,
                        distance: 0,
                    });
                }
            }
        }
        prefix_hits.sort_by(|a, b| {
            b.popularity
                .cmp(&a.popularity)
                .then_with(|| a.term.chars().count().cmp(&b.term.chars().count()))
                .then_with(|| a.term.cmp(b.term))
        });
        prefix_hits.truncate(limit);

        if prefix_hits.len() >= limit || max_distance == 0 {
            return prefix_hits;
        }

        let remaining = limit.saturating_sub(prefix_hits.len());
        let candidates: Vec<&'a str> = self
            .entries
            .keys()
            .map(String::as_str)
            .filter(|term| !seen.contains(*term))
            .collect();
        let mut fuzzy_hits: Vec<QuerySuggestion<'a>> =
            fuzzy_rank_terms(query, &candidates, max_distance, self.entries.len())
                .into_iter()
                .filter_map(|m| {
                    let popularity = self.entries.get(m.term).copied()?;
                    Some(QuerySuggestion {
                        term: m.term,
                        kind: SuggestionKind::Fuzzy,
                        popularity,
                        distance: m.distance,
                    })
                })
                .collect();
        fuzzy_hits.sort_by(|a, b| {
            a.distance
                .cmp(&b.distance)
                .then_with(|| b.popularity.cmp(&a.popularity))
                .then_with(|| a.term.chars().count().cmp(&b.term.chars().count()))
                .then_with(|| a.term.cmp(b.term))
        });
        fuzzy_hits.truncate(remaining);
        prefix_hits.extend(fuzzy_hits);
        prefix_hits
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ranks_prefix_by_popularity_even_when_late_lexically() {
        let mut ranker = QuerySuggestionRanker::default();
        ranker.insert("app/alpha", 5);
        ranker.insert("app/beta", 5);
        ranker.insert("app/zeta", 900);

        let hits = ranker.suggest("app/", 2, 2);
        assert_eq!(
            hits,
            vec![
                QuerySuggestion {
                    term: "app/zeta",
                    kind: SuggestionKind::Prefix,
                    popularity: 900,
                    distance: 0,
                },
                QuerySuggestion {
                    term: "app/beta",
                    kind: SuggestionKind::Prefix,
                    popularity: 5,
                    distance: 0,
                },
            ]
        );
    }

    #[test]
    fn falls_back_to_fuzzy_without_duplicating_prefix_hits() {
        let mut ranker = QuerySuggestionRanker::default();
        ranker.insert("Config", 10);
        ranker.insert("configure", 80);
        ranker.insert("conifg", 200);
        ranker.insert("other", 500);

        let hits = ranker.suggest("config", 1, 3);
        assert_eq!(
            hits,
            vec![
                QuerySuggestion {
                    term: "configure",
                    kind: SuggestionKind::Prefix,
                    popularity: 80,
                    distance: 0,
                },
                QuerySuggestion {
                    term: "Config",
                    kind: SuggestionKind::Prefix,
                    popularity: 10,
                    distance: 0,
                },
                QuerySuggestion {
                    term: "conifg",
                    kind: SuggestionKind::Fuzzy,
                    popularity: 200,
                    distance: 1,
                },
            ]
        );
    }

    #[test]
    fn handles_unicode_casing_updates_removal_and_zero_limit() {
        let mut ranker = QuerySuggestionRanker::default();
        assert!(ranker.is_empty());
        assert_eq!(ranker.insert("Café", 10), None);
        assert_eq!(ranker.insert("café", 25), None);
        assert_eq!(ranker.len(), 2);
        assert_eq!(ranker.insert("Café", 50), Some(10));
        assert_eq!(ranker.len(), 2);

        assert_eq!(ranker.suggest("CAF", 1, 0), []);
        let both = ranker.suggest("CAF", 0, 5);
        assert_eq!(
            both.iter().map(|h| h.term).collect::<Vec<_>>(),
            vec!["Café", "café"]
        );

        assert_eq!(ranker.remove("Café"), Some(50));
        assert_eq!(ranker.remove("Café"), None);
        assert_eq!(ranker.len(), 1);
        assert_eq!(ranker.get("café"), Some(25));
        assert_eq!(ranker.suggest("caf", 0, 5)[0].term, "café");
    }

    #[test]
    fn disables_fuzzy_fallback_when_max_distance_is_zero() {
        let mut ranker = QuerySuggestionRanker::default();
        ranker.insert("metrics", 10);
        assert_eq!(ranker.suggest("metrcs", 0, 5), []);
        assert_eq!(
            ranker.suggest("metrcs", 1, 5)[0].kind,
            SuggestionKind::Fuzzy
        );
    }
}
