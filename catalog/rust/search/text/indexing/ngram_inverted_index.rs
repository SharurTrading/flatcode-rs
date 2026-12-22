//! Updatable Unicode character n-gram inverted index.
//!
//! ```rust
//! use app_components::ngram_inverted_index::NgramInvertedIndex;
//!
//! let mut index = NgramInvertedIndex::new(3).map_err(|_| "width")?;
//! index.replace(1, "café menu");
//! index.replace(2, "coffee shop");
//!
//! let hits = index.search("café");
//! assert_eq!(hits, vec![(1, 2)]);
//! Ok::<(), &str>(())
//! ```

use std::{
    collections::{BTreeMap, BTreeSet},
    error::Error,
    fmt,
};

/// Validation failure returned by [`NgramInvertedIndex::new`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NgramError {
    /// Character n-gram width was outside the supported range `2..=5`.
    InvalidWidth {
        /// Supplied width.
        n: usize,
    },
}

impl fmt::Display for NgramError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidWidth { n } => write!(f, "n-gram width must be in 2..=5, received {n}"),
        }
    }
}

impl Error for NgramError {}

/// Owned updatable inverted index over lowercased Unicode scalar n-grams.
///
/// Sliding windows of `n` lowercased Unicode scalar values are indexed per
/// document. Replacement drops old n-grams before indexing new text, and
/// removal prunes empty posting sets.
#[derive(Clone, Debug)]
pub struct NgramInvertedIndex {
    n: usize,
    docs: BTreeMap<u64, BTreeSet<String>>,
    postings: BTreeMap<String, BTreeSet<u64>>,
}

impl NgramInvertedIndex {
    /// Creates an empty index with character n-gram width `n` in `2..=5`.
    ///
    /// # Errors
    /// Returns [`NgramError::InvalidWidth`] if `n` is outside `2..=5`.
    pub const fn new(n: usize) -> Result<Self, NgramError> {
        if n < 2 || n > 5 {
            return Err(NgramError::InvalidWidth { n });
        }
        Ok(Self {
            n,
            docs: BTreeMap::new(),
            postings: BTreeMap::new(),
        })
    }

    /// Configured character n-gram width (`2..=5`).
    #[must_use]
    pub const fn width(&self) -> usize {
        self.n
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

    /// Inserts or replaces a document, dropping all prior n-grams for `id`.
    pub fn replace(&mut self, id: u64, text: &str) {
        self.remove(id);
        let grams = extract_ngrams(text, self.n);
        for gram in &grams {
            self.postings.entry(gram.clone()).or_default().insert(id);
        }
        self.docs.insert(id, grams);
    }

    /// Removes a document and prunes empty postings. Returns `true` if present.
    pub fn remove(&mut self, id: u64) -> bool {
        let Some(grams) = self.docs.remove(&id) else {
            return false;
        };
        for gram in grams {
            if let Some(ids) = self.postings.get_mut(&gram) {
                ids.remove(&id);
                if ids.is_empty() {
                    self.postings.remove(&gram);
                }
            }
        }
        true
    }

    /// Searches matching documents ranked by distinct overlapping query n-gram
    /// count descending, then ascending `doc_id`.
    ///
    /// Queries shorter than the configured width return an empty list.
    #[must_use]
    pub fn search(&self, query: &str) -> Vec<(u64, usize)> {
        let grams = extract_ngrams(query, self.n);
        if grams.is_empty() {
            return Vec::new();
        }
        let mut counts: BTreeMap<u64, usize> = BTreeMap::new();
        for gram in &grams {
            let Some(ids) = self.postings.get(gram) else {
                continue;
            };
            for &id in ids {
                let entry = counts.entry(id).or_insert(0);
                *entry = entry.saturating_add(1);
            }
        }
        let mut ranked: Vec<(u64, usize)> = counts.into_iter().collect();
        ranked.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        ranked
    }
}

fn extract_ngrams(text: &str, n: usize) -> BTreeSet<String> {
    let chars: Vec<char> = text.chars().flat_map(char::to_lowercase).collect();
    if chars.len() < n {
        return BTreeSet::new();
    }
    let mut grams = BTreeSet::new();
    for window in chars.windows(n) {
        grams.insert(window.iter().collect());
    }
    grams
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_ngram_width_bounds() {
        assert_eq!(
            NgramInvertedIndex::new(0).err(),
            Some(NgramError::InvalidWidth { n: 0 })
        );
        assert_eq!(
            NgramInvertedIndex::new(1).err(),
            Some(NgramError::InvalidWidth { n: 1 })
        );
        assert_eq!(
            NgramInvertedIndex::new(6).err(),
            Some(NgramError::InvalidWidth { n: 6 })
        );
        for width in 2..=5 {
            let index = NgramInvertedIndex::new(width).unwrap();
            assert_eq!(index.width(), width);
            assert!(index.is_empty());
        }
    }

    #[test]
    fn ranks_by_distinct_ngram_overlap_and_breaks_ties_by_id() {
        let mut index = NgramInvertedIndex::new(3).unwrap();
        index.replace(10, "searching");
        index.replace(20, "search");
        index.replace(5, "search");
        index.replace(30, "ear");
        let hits = index.search("search");
        assert_eq!(hits, vec![(5, 4), (10, 4), (20, 4), (30, 1)]);
    }

    #[test]
    fn handles_unicode_case_folding_and_short_inputs() {
        let mut index = NgramInvertedIndex::new(2).unwrap();
        index.replace(1, "ÜBER");
        index.replace(2, "東京都");
        index.replace(3, "a");
        assert_eq!(index.search("über"), vec![(1, 3)]);
        assert_eq!(index.search("京都"), vec![(2, 1)]);
        assert_eq!(index.search("a"), []);
        assert_eq!(index.search(""), []);
    }

    #[test]
    fn replaces_and_removes_documents_without_stale_postings() {
        let mut index = NgramInvertedIndex::new(3).unwrap();
        index.replace(1, "alpha");
        index.replace(1, "omega");
        assert_eq!(index.len(), 1);
        assert_eq!(index.search("alp"), []);
        assert_eq!(index.search("meg"), vec![(1, 1)]);
        assert!(index.remove(1));
        assert!(!index.remove(1));
        assert!(index.is_empty());
        assert_eq!(index.search("meg"), []);
    }
}
