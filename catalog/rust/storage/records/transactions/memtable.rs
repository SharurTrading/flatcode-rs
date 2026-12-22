//! In-memory sorted write buffer with tombstones and a byte-size estimate.

use std::collections::BTreeMap;
use std::ops::RangeBounds;

/// One stored entry: `None` value is a tombstone.
#[derive(Debug)]
struct Entry<V> {
    /// Live value, or `None` for a tombstone.
    value: Option<V>,
    /// Caller-supplied size estimate of the latest write for this key.
    entry_bytes: usize,
}

/// Sorted in-memory table buffering puts and deletes before a flush.
///
/// A delete stores a tombstone even for a key that was never present, so
/// a later merge can suppress older copies of that key held elsewhere.
/// `entry_bytes` is an opaque caller estimate (serialized key plus value,
/// say); only the latest estimate per key counts toward
/// [`Memtable::estimated_bytes`].
#[derive(Debug)]
pub struct Memtable<K, V> {
    entries: BTreeMap<K, Entry<V>>,
    live_count: usize,
    tombstone_count: usize,
    estimated_bytes: usize,
}

impl<K: Ord + Clone, V: Clone> Default for Memtable<K, V> {
    fn default() -> Self {
        Self::new()
    }
}

impl<K: Ord + Clone, V: Clone> Memtable<K, V> {
    /// Create an empty table.
    #[must_use]
    pub fn new() -> Self {
        Self {
            entries: BTreeMap::new(),
            live_count: 0,
            tombstone_count: 0,
            estimated_bytes: 0,
        }
    }

    /// Insert or replace the live value for `key`.
    pub fn put(&mut self, key: K, value: V, entry_bytes: usize) {
        self.store(key, Some(value), entry_bytes);
    }

    /// Record a tombstone for `key`, whether or not it was present.
    pub fn delete(&mut self, key: K, entry_bytes: usize) {
        self.store(key, None, entry_bytes);
    }

    fn store(&mut self, key: K, value: Option<V>, entry_bytes: usize) {
        let is_live = value.is_some();
        if let Some(previous) = self.entries.insert(key, Entry { value, entry_bytes }) {
            self.estimated_bytes = self
                .estimated_bytes
                .saturating_sub(previous.entry_bytes)
                .saturating_add(entry_bytes);
            match (previous.value.is_some(), is_live) {
                (true, false) => {
                    self.live_count = self.live_count.saturating_sub(1);
                    self.tombstone_count = self.tombstone_count.saturating_add(1);
                }
                (false, true) => {
                    self.tombstone_count = self.tombstone_count.saturating_sub(1);
                    self.live_count = self.live_count.saturating_add(1);
                }
                _ => {}
            }
        } else {
            self.estimated_bytes = self.estimated_bytes.saturating_add(entry_bytes);
            if is_live {
                self.live_count = self.live_count.saturating_add(1);
            } else {
                self.tombstone_count = self.tombstone_count.saturating_add(1);
            }
        }
    }

    /// Return the live value for `key`; tombstoned and absent keys both
    /// give `None` (use [`Memtable::is_tombstoned`] to distinguish).
    #[must_use]
    pub fn get(&self, key: &K) -> Option<&V> {
        self.entries.get(key).and_then(|entry| entry.value.as_ref())
    }

    /// Return the raw entry for `key`: `Some(None)` is a tombstone and
    /// `None` means the key was never written.
    #[must_use]
    pub fn get_entry(&self, key: &K) -> Option<&Option<V>> {
        self.entries.get(key).map(|entry| &entry.value)
    }

    /// Return whether `key` currently holds a tombstone.
    #[must_use]
    pub fn is_tombstoned(&self, key: &K) -> bool {
        matches!(self.entries.get(key), Some(entry) if entry.value.is_none())
    }

    /// Return the number of live (non-tombstone) entries.
    #[must_use]
    pub const fn len(&self) -> usize {
        self.live_count
    }

    /// Return whether there are no live entries.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.live_count == 0
    }

    /// Return the number of tombstones.
    #[must_use]
    pub const fn tombstone_count(&self) -> usize {
        self.tombstone_count
    }

    /// Return the sum of the latest `entry_bytes` over all keys,
    /// tombstones included.
    #[must_use]
    pub const fn estimated_bytes(&self) -> usize {
        self.estimated_bytes
    }

    /// Return whether the estimate has reached `byte_limit`.
    #[must_use]
    pub const fn should_flush(&self, byte_limit: usize) -> bool {
        self.estimated_bytes >= byte_limit
    }

    /// Iterate live entries within `range` in ascending key order;
    /// tombstones are skipped.
    pub fn scan<R: RangeBounds<K>>(&self, range: R) -> impl Iterator<Item = (&K, &V)> + '_ {
        self.entries
            .range(range)
            .filter_map(|(key, entry)| entry.value.as_ref().map(|value| (key, value)))
    }

    /// Consume the table into all entries (tombstones included) in
    /// ascending key order, ready to write as a sorted run.
    #[must_use]
    pub fn freeze(self) -> Vec<(K, Option<V>)> {
        self.entries
            .into_iter()
            .map(|(key, entry)| (key, entry.value))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn put_then_get_returns_live_value() {
        let mut table = Memtable::new();
        table.put("a", 1_u32, 8);
        assert_eq!(table.get(&"a"), Some(&1));
        assert_eq!(table.get_entry(&"a"), Some(&Some(1)));
        assert!(!table.is_tombstoned(&"a"));
        assert_eq!(table.len(), 1);
    }

    #[test]
    fn delete_of_absent_key_stores_tombstone() {
        let mut table = Memtable::new();
        table.delete("gone", 4);
        assert_eq!(table.get(&"gone"), None);
        assert_eq!(table.get_entry(&"gone"), Some(&None::<u32>));
        assert!(table.is_tombstoned(&"gone"));
        assert_eq!(table.len(), 0);
        assert_eq!(table.tombstone_count(), 1);
        assert!(table.is_empty());
    }

    #[test]
    fn replacement_adjusts_counts_and_estimated_bytes() {
        let mut table = Memtable::new();
        table.put("k", 1_u32, 10);
        table.put("k", 2, 25);
        assert_eq!(table.len(), 1);
        assert_eq!(table.estimated_bytes(), 25);
        table.delete("k", 3);
        assert_eq!(table.len(), 0);
        assert_eq!(table.tombstone_count(), 1);
        assert_eq!(table.estimated_bytes(), 3);
        table.put("k", 9, 7);
        assert_eq!(table.len(), 1);
        assert_eq!(table.tombstone_count(), 0);
        assert_eq!(table.estimated_bytes(), 7);
    }

    #[test]
    fn should_flush_at_exact_limit() {
        let mut table = Memtable::new();
        table.put(1_u32, "x", 40);
        table.put(2, "y", 60);
        assert!(!table.should_flush(101));
        assert!(table.should_flush(100));
        assert!(table.should_flush(1));
    }

    #[test]
    fn scan_skips_tombstones_and_honors_range() {
        let mut table = Memtable::new();
        for key in 1_u32..=5 {
            table.put(key, key.saturating_mul(10), 1);
        }
        table.delete(3, 1);
        let scanned: Vec<(u32, u32)> = table.scan(2..=5).map(|(k, v)| (*k, *v)).collect();
        assert_eq!(scanned, [(2, 20), (4, 40), (5, 50)]);
        let all: Vec<u32> = table.scan(..).map(|(k, _)| *k).collect();
        assert_eq!(all, [1, 2, 4, 5]);
    }

    #[test]
    fn freeze_is_sorted_and_includes_tombstones() {
        let mut table = Memtable::new();
        table.put("b", 2_u32, 1);
        table.put("a", 1, 1);
        table.delete("c", 1);
        table.put("b", 22, 1);
        assert_eq!(
            table.freeze(),
            [("a", Some(1)), ("b", Some(22)), ("c", None)]
        );
    }

    #[test]
    fn absent_key_is_neither_live_nor_tombstoned() {
        let table: Memtable<u32, u32> = Memtable::new();
        assert_eq!(table.get(&7), None);
        assert_eq!(table.get_entry(&7), None);
        assert!(!table.is_tombstoned(&7));
        assert_eq!(table.scan(..).count(), 0);
        assert_eq!(table.freeze(), Vec::new());
    }
}
