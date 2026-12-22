//! Versioned record search index that ignores stale writes and tombstones cleanly.
//!
//! ```rust
//! use app_components::searchable_history_index::SearchableHistoryIndex;
//! type ApplyOutcome = app_components::searchable_history_index::ApplyOutcome;
//!
//! let mut index = SearchableHistoryIndex::default();
//! assert_eq!(
//!     index.upsert(1, 2, "blue lamp", "blue lamp"),
//!     ApplyOutcome::Applied
//! );
//! // Stale revision 1 cannot resurrect or overwrite revision 2.
//! assert_eq!(
//!     index.upsert(1, 1, "old red lamp", "old red lamp"),
//!     ApplyOutcome::IgnoredStale
//! );
//! // Deletion at revision 3 hides the record and blocks older upserts.
//! assert_eq!(index.delete(1, 3), ApplyOutcome::Deleted);
//! assert_eq!(
//!     index.upsert(1, 2, "zombie", "zombie"),
//!     ApplyOutcome::IgnoredStale
//! );
//! assert_eq!(
//!     index.page("lamp", 0, std::num::NonZeroUsize::MIN),
//!     (0, vec![])
//! );
//! ```

use crate::record_index::RecordIndex;
use std::{collections::BTreeMap, num::NonZeroUsize};

/// Outcome of applying a versioned mutation to [`SearchableHistoryIndex`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ApplyOutcome {
    /// Mutation had a strictly higher revision and updated the live index.
    Applied,
    /// Tombstone had a strictly higher revision and removed the live record.
    Deleted,
    /// Mutation was ignored because an equal or newer revision was already seen.
    IgnoredStale,
}

/// Synchronizes a [`RecordIndex`] against out-of-order ingestion and tombstones.
///
/// Tracks the highest observed revision per ID even after deletion so stale
/// upserts can never resurrect deleted records or overwrite newer versions.
#[derive(Debug)]
pub struct SearchableHistoryIndex<T> {
    revisions: BTreeMap<u64, u64>,
    live: RecordIndex<T>,
}

impl<T> Default for SearchableHistoryIndex<T> {
    fn default() -> Self {
        Self {
            revisions: BTreeMap::new(),
            live: RecordIndex::default(),
        }
    }
}

impl<T> SearchableHistoryIndex<T> {
    /// Applies a live record at `revision` only when `revision` is strictly
    /// greater than the highest revision previously observed for `id`.
    /// Stale or replaced `record` values are dropped.
    pub fn upsert(&mut self, id: u64, revision: u64, record: T, text: &str) -> ApplyOutcome {
        if self
            .revisions
            .get(&id)
            .is_some_and(|&current| revision <= current)
        {
            return ApplyOutcome::IgnoredStale;
        }
        self.revisions.insert(id, revision);
        self.live.replace(id, record, text);
        ApplyOutcome::Applied
    }

    /// Records a deletion tombstone at `revision` only when `revision` is
    /// strictly greater than the highest revision previously observed for `id`.
    pub fn delete(&mut self, id: u64, revision: u64) -> ApplyOutcome {
        if self
            .revisions
            .get(&id)
            .is_some_and(|&current| revision <= current)
        {
            return ApplyOutcome::IgnoredStale;
        }
        self.revisions.insert(id, revision);
        self.live.remove(id);
        ApplyOutcome::Deleted
    }

    /// Highest revision observed for `id`, including tombstones.
    #[must_use]
    pub fn revision_of(&self, id: u64) -> Option<u64> {
        self.revisions.get(&id).copied()
    }

    /// Borrows the current live record if not deleted.
    #[must_use]
    pub fn get(&self, id: u64) -> Option<&T> {
        self.live.get(id)
    }

    /// Returns ranked page of live record IDs and total match count.
    #[must_use]
    pub fn page(&self, query: &str, page: usize, size: NonZeroUsize) -> (usize, Vec<u64>) {
        self.live.page(query, page, size)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ignores_stale_and_duplicate_revisions_without_overwriting_newer_data() {
        let mut index = SearchableHistoryIndex::default();
        assert_eq!(
            index.upsert(1, 5, "v5", "latest note"),
            ApplyOutcome::Applied
        );
        assert_eq!(
            index.upsert(1, 5, "dup", "duplicate note"),
            ApplyOutcome::IgnoredStale
        );
        assert_eq!(
            index.upsert(1, 3, "old", "stale note"),
            ApplyOutcome::IgnoredStale
        );
        assert_eq!(index.get(1), Some(&"v5"));
        assert_eq!(index.page("stale", 0, NonZeroUsize::MIN), (0, vec![]));
        assert_eq!(index.page("latest", 0, NonZeroUsize::MIN), (1, vec![1]));
    }

    #[test]
    fn tombstone_blocks_older_upsert_but_newer_revision_recreates_record() {
        let mut index = SearchableHistoryIndex::default();
        assert_eq!(index.upsert(7, 1, "first", "alpha"), ApplyOutcome::Applied);
        assert_eq!(index.delete(7, 2), ApplyOutcome::Deleted);
        assert_eq!(index.get(7), None);
        assert_eq!(index.revision_of(7), Some(2));
        assert_eq!(
            index.upsert(7, 2, "tie", "alpha"),
            ApplyOutcome::IgnoredStale
        );
        assert_eq!(index.upsert(7, 4, "reborn", "beta"), ApplyOutcome::Applied);
        assert_eq!(index.get(7), Some(&"reborn"));
        assert_eq!(index.page("beta", 0, NonZeroUsize::MIN), (1, vec![7]));
    }

    #[test]
    fn tombstone_before_older_upsert_and_revision_zero_work_correctly() {
        let mut index = SearchableHistoryIndex::default();
        assert_eq!(index.delete(99, 5), ApplyOutcome::Deleted);
        assert_eq!(
            index.upsert(99, 4, "late", "late arrival"),
            ApplyOutcome::IgnoredStale
        );
        assert_eq!(index.get(99), None);
        assert_eq!(index.upsert(1, 0, "zero", "genesis"), ApplyOutcome::Applied);
        assert_eq!(index.revision_of(1), Some(0));
        assert_eq!(
            index.upsert(1, 0, "dup", "genesis"),
            ApplyOutcome::IgnoredStale
        );
    }
}
