//! Catalog of snapshot metadata ordered by creation tick.

/// Metadata for one snapshot.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SnapshotEntry<I> {
    /// Caller-chosen snapshot identifier.
    pub id: I,
    /// Logical creation tick; higher means newer.
    pub created_tick: u64,
    /// Snapshot size in bytes.
    pub bytes: u64,
    /// Caller-computed content checksum.
    pub checksum: u32,
}

impl<I> SnapshotEntry<I> {
    /// Create an entry from its fields.
    #[must_use]
    pub const fn new(id: I, created_tick: u64, bytes: u64, checksum: u32) -> Self {
        Self {
            id,
            created_tick,
            bytes,
            checksum,
        }
    }
}

/// Collection of [`SnapshotEntry`] values with unique ids.
///
/// Ordering is by `(created_tick, insertion order)`: among entries with
/// equal ticks the later-added one is newer, so re-snapshotting at the
/// same tick supersedes the earlier entry for "latest" queries.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SnapshotCatalog<I> {
    entries: Vec<SnapshotEntry<I>>,
}

impl<I> Default for SnapshotCatalog<I> {
    fn default() -> Self {
        Self::new()
    }
}

impl<I> SnapshotCatalog<I> {
    /// Create an empty catalog.
    #[must_use]
    pub fn new() -> Self {
        Self {
            entries: Vec::new(),
        }
    }
}

impl<I: Eq + Clone> SnapshotCatalog<I> {
    /// Add an entry.
    ///
    /// # Errors
    /// Returns the entry unchanged when its id is already present.
    pub fn add(&mut self, entry: SnapshotEntry<I>) -> Result<(), SnapshotEntry<I>> {
        if self.entries.iter().any(|held| held.id == entry.id) {
            return Err(entry);
        }
        self.entries.push(entry);
        Ok(())
    }

    /// Return the newest entry by `(created_tick, insertion order)`.
    #[must_use]
    pub fn latest(&self) -> Option<&SnapshotEntry<I>> {
        self.newest_matching(|_| true)
    }

    /// Return the newest entry created at or before `tick`.
    #[must_use]
    pub fn at_or_before(&self, tick: u64) -> Option<&SnapshotEntry<I>> {
        self.newest_matching(|entry| entry.created_tick <= tick)
    }

    fn newest_matching(
        &self,
        accept: impl Fn(&SnapshotEntry<I>) -> bool,
    ) -> Option<&SnapshotEntry<I>> {
        self.entries
            .iter()
            .enumerate()
            .filter(|(_, entry)| accept(entry))
            .max_by(|(left_index, left), (right_index, right)| {
                (left.created_tick, *left_index).cmp(&(right.created_tick, *right_index))
            })
            .map(|(_, entry)| entry)
    }

    /// Remove and return the entry with `id`, if present.
    pub fn remove(&mut self, id: &I) -> Option<SnapshotEntry<I>> {
        let position = self.entries.iter().position(|held| &held.id == id)?;
        Some(self.entries.remove(position))
    }

    /// Return the saturating sum of all entry sizes.
    #[must_use]
    pub fn total_bytes(&self) -> u64 {
        self.entries
            .iter()
            .fold(0_u64, |total, entry| total.saturating_add(entry.bytes))
    }

    /// Return all entries sorted by `(created_tick, insertion order)`.
    #[must_use]
    pub fn entries(&self) -> Vec<&SnapshotEntry<I>> {
        let mut ordered: Vec<(usize, &SnapshotEntry<I>)> =
            self.entries.iter().enumerate().collect();
        ordered.sort_by(|(left_index, left), (right_index, right)| {
            (left.created_tick, *left_index).cmp(&(right.created_tick, *right_index))
        });
        ordered.into_iter().map(|(_, entry)| entry).collect()
    }

    /// Return how many entries the catalog holds.
    #[must_use]
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Return whether the catalog is empty.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(id: u32, tick: u64, bytes: u64) -> SnapshotEntry<u32> {
        SnapshotEntry::new(id, tick, bytes, id.wrapping_mul(31))
    }

    fn catalog() -> SnapshotCatalog<u32> {
        let mut catalog = SnapshotCatalog::new();
        catalog.add(entry(1, 10, 100)).expect("first add");
        catalog.add(entry(2, 30, 300)).expect("second add");
        catalog.add(entry(3, 20, 200)).expect("third add");
        catalog
    }

    #[test]
    fn latest_is_the_highest_tick_not_the_last_added() {
        assert_eq!(catalog().latest().map(|held| held.id), Some(2));
    }

    #[test]
    fn equal_ticks_let_the_later_added_entry_win() {
        let mut tied = SnapshotCatalog::new();
        tied.add(entry(1, 50, 1)).expect("first add");
        tied.add(entry(2, 50, 1)).expect("second add");
        assert_eq!(tied.latest().map(|held| held.id), Some(2));
        assert_eq!(tied.at_or_before(50).map(|held| held.id), Some(2));
    }

    #[test]
    fn duplicate_id_returns_the_entry_unchanged() {
        let mut single = SnapshotCatalog::new();
        single.add(entry(7, 1, 10)).expect("first add");
        let rejected = single.add(entry(7, 9, 90)).expect_err("duplicate id");
        assert_eq!(rejected, entry(7, 9, 90));
        assert_eq!(single.len(), 1);
        assert_eq!(single.latest().map(|held| held.created_tick), Some(1));
    }

    #[test]
    fn at_or_before_picks_the_newest_within_the_tick() {
        let full = catalog();
        assert_eq!(full.at_or_before(20).map(|held| held.id), Some(3));
        assert_eq!(full.at_or_before(19).map(|held| held.id), Some(1));
        assert_eq!(full.at_or_before(9), None);
    }

    #[test]
    fn entries_are_sorted_by_tick_then_insertion() {
        let ids: Vec<u32> = catalog().entries().iter().map(|held| held.id).collect();
        assert_eq!(ids, [1, 3, 2]);
    }

    #[test]
    fn remove_returns_the_entry_and_shrinks_totals() {
        let mut full = catalog();
        assert_eq!(full.total_bytes(), 600);
        assert_eq!(full.remove(&2), Some(entry(2, 30, 300)));
        assert_eq!(full.remove(&2), None);
        assert_eq!(full.total_bytes(), 300);
        assert_eq!(full.latest().map(|held| held.id), Some(3));
    }

    #[test]
    fn empty_catalog_answers_are_none_and_zero() {
        let empty: SnapshotCatalog<u32> = SnapshotCatalog::new();
        assert!(empty.is_empty());
        assert_eq!(empty.len(), 0);
        assert_eq!(empty.latest(), None);
        assert_eq!(empty.at_or_before(u64::MAX), None);
        assert_eq!(empty.total_bytes(), 0);
        assert_eq!(empty.entries(), Vec::<&SnapshotEntry<u32>>::new());
    }

    #[test]
    fn total_bytes_saturates() {
        let mut huge = SnapshotCatalog::new();
        huge.add(entry(1, 1, u64::MAX)).expect("first add");
        huge.add(entry(2, 2, u64::MAX)).expect("second add");
        assert_eq!(huge.total_bytes(), u64::MAX);
    }
}
