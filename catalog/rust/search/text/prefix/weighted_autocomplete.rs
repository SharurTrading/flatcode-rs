//! Weighted top-k autocomplete built over [`PrefixTrie`].
//!
//! ```rust
//! use app_components::weighted_autocomplete::WeightedAutocomplete;
//!
//! let mut index = WeightedAutocomplete::default();
//! index.insert("billing/invoices", 50, Some(10));
//! index.insert("billing/items", 80, None);
//! index.insert("billing/alerts", 80, Some(5));
//!
//! let top = index.complete("billing/", 2);
//! assert_eq!(
//!     top,
//!     vec![
//!         (
//!             "billing/alerts".to_owned(),
//!             app_components::weighted_autocomplete::CompletionScore {
//!                 weight: 80,
//!                 recency: Some(5),
//!             },
//!         ),
//!         (
//!             "billing/items".to_owned(),
//!             app_components::weighted_autocomplete::CompletionScore {
//!                 weight: 80,
//!                 recency: None,
//!             },
//!         ),
//!     ]
//! );
//! ```

pub use crate::prefix_trie::PrefixTrie;

/// Ranking metadata attached to an autocomplete entry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CompletionScore {
    /// Popularity weight; larger values rank first.
    pub weight: u64,
    /// Optional recency rank; larger values rank first and `None` ranks below `Some(_)`.
    pub recency: Option<u64>,
}

/// Updatable UTF-8-safe prefix autocomplete returning top-k completions ranked
/// by `weight` descending, `recency` descending, and lexical key order ascending.
#[derive(Clone, Debug, Default)]
pub struct WeightedAutocomplete {
    trie: PrefixTrie<CompletionScore>,
}

impl WeightedAutocomplete {
    /// Number of stored completion entries.
    #[must_use]
    pub fn len(&self) -> usize {
        self.trie.len()
    }

    /// Returns `true` when no completion entries are stored.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.trie.is_empty()
    }

    /// Inserts or updates `key` with popularity `weight` and optional `recency`
    /// rank, returning the previous score if `key` existed.
    pub fn insert(
        &mut self,
        key: &str,
        weight: u64,
        recency: Option<u64>,
    ) -> Option<CompletionScore> {
        self.trie.insert(key, CompletionScore { weight, recency })
    }

    /// Returns the stored score for exact `key`, if present.
    #[must_use]
    pub fn get(&self, key: &str) -> Option<CompletionScore> {
        self.trie.get(key).copied()
    }

    /// Removes `key` and returns its previous score if present.
    pub fn remove(&mut self, key: &str) -> Option<CompletionScore> {
        self.trie.remove(key)
    }

    /// Returns up to `limit` entries beginning with `prefix`, sorted by
    /// `weight` descending, `recency` descending, and lexical order ascending.
    ///
    /// Evaluates every matching entry before truncating so high-weight entries
    /// appearing later lexically are never dropped.
    #[must_use]
    pub fn complete(&self, prefix: &str, limit: usize) -> Vec<(String, CompletionScore)> {
        if limit == 0 || self.trie.is_empty() {
            return Vec::new();
        }
        let mut candidates: Vec<(String, CompletionScore)> = self
            .trie
            .complete(prefix, self.trie.len())
            .into_iter()
            .map(|(key, &score)| (key, score))
            .collect();
        candidates.sort_by(|a, b| {
            b.1.weight
                .cmp(&a.1.weight)
                .then_with(|| b.1.recency.cmp(&a.1.recency))
                .then_with(|| a.0.cmp(&b.0))
        });
        candidates.truncate(limit);
        candidates
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ranks_by_weight_then_recency_then_lexical_order_across_all_matches() {
        let mut index = WeightedAutocomplete::default();
        index.insert("a-low", 10, Some(99));
        index.insert("z-high", 100, Some(1));
        index.insert("m-high-newer", 100, Some(2));
        index.insert("b-high-no-recency", 100, None);
        index.insert("a-high-no-recency", 100, None);
        index.insert("other", 999, Some(999));

        assert_eq!(
            index.complete("", 1),
            vec![(
                "other".to_owned(),
                CompletionScore {
                    weight: 999,
                    recency: Some(999)
                }
            )]
        );
        let a_matches = index.complete("a", 5);
        assert_eq!(a_matches[0].0, "a-high-no-recency");
        assert_eq!(a_matches[1].0, "a-low");

        let mut scoped = WeightedAutocomplete::default();
        scoped.insert("p/a", 10, Some(1));
        scoped.insert("p/z", 50, None);
        scoped.insert("p/m", 50, Some(3));
        scoped.insert("p/b", 50, Some(3));
        let top = scoped.complete("p/", 3);
        assert_eq!(
            top.into_iter().map(|(k, _)| k).collect::<Vec<_>>(),
            vec!["p/b", "p/m", "p/z"]
        );
    }

    #[test]
    fn supports_unicode_updates_removal_and_zero_limit() {
        let mut index = WeightedAutocomplete::default();
        assert!(index.is_empty());
        assert_eq!(index.insert("café-latte", 20, Some(1)), None);
        assert_eq!(
            index.insert("café-latte", 40, Some(2)),
            Some(CompletionScore {
                weight: 20,
                recency: Some(1)
            })
        );
        index.insert("café-mocha", 30, Some(5));
        assert_eq!(
            index.get("café-latte"),
            Some(CompletionScore {
                weight: 40,
                recency: Some(2)
            })
        );
        assert_eq!(index.complete("café", 0), []);
        assert_eq!(index.complete("tea", 5), []);
        assert_eq!(index.complete("café", 1)[0].0, "café-latte");
        assert_eq!(
            index.remove("café-latte"),
            Some(CompletionScore {
                weight: 40,
                recency: Some(2)
            })
        );
        assert_eq!(index.remove("café-latte"), None);
        assert_eq!(index.len(), 1);
        assert_eq!(index.complete("café", 5)[0].0, "café-mocha");
    }
}
