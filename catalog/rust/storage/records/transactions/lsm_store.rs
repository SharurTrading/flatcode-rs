//! A minimal LSM key-value store: a memtable over flushed sorted runs.

use crate::bloom_filter::{BloomFilter, BloomFilterError};
use crate::memtable::Memtable;
use std::collections::BTreeMap;

/// One flushed run: entries sorted by key, with a Bloom filter over the keys.
#[derive(Debug)]
struct Run<K, V> {
    /// All entries, tombstones included, in ascending key order.
    entries: Vec<(K, Option<V>)>,
    /// Membership filter over every entry key, tombstoned keys included.
    bloom: BloomFilter,
}

/// Log-structured merge store buffering writes in a memtable over sorted runs.
///
/// Puts and deletes land in the memtable; [`LsmStore::flush`] freezes it
/// into an immutable sorted run with a Bloom filter. A lookup consults
/// the memtable first and then the runs newest to oldest, skipping any
/// run whose filter refutes the key. A tombstone stops the lookup: the
/// key reads as absent and older runs are not consulted. The filter is
/// keyed by caller hashes (`hash_of`), because a persisted or rebuilt
/// filter must not depend on `std`'s unstable hasher output; the hash
/// function must stay fixed for the life of the store.
///
/// [`LsmStore::compact`] merges all runs into one, newest write winning
/// per key, and drops tombstones, which is safe because no older run
/// remains below the merged one. Compaction does not include the
/// memtable, whose tombstones must keep shadowing the merged run.
///
/// ```
/// use app_components::lsm_store::LsmStore;
/// let mut store = LsmStore::new(|key: &u64| *key, 1024, 3)?;
/// store.put(1_u64, "one", 4);
/// store.flush();
/// store.delete(1, 4);
/// assert_eq!(store.get(&1), None);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub struct LsmStore<K: Ord + Clone, V: Clone> {
    memtable: Memtable<K, V>,
    /// Flushed runs, oldest first; lookups walk them in reverse.
    runs: Vec<Run<K, V>>,
    hash_of: fn(&K) -> u64,
    /// Validated empty filter cloned for each new run.
    empty_filter: BloomFilter,
}

impl<K: Ord + Clone, V: Clone> LsmStore<K, V> {
    /// Create an empty store whose filters use `bloom_bits` bits probed
    /// `bloom_hashes` times per key.
    ///
    /// # Errors
    /// Returns the [`BloomFilterError`] for a zero bit or hash count.
    pub fn new(
        hash_of: fn(&K) -> u64,
        bloom_bits: usize,
        bloom_hashes: usize,
    ) -> Result<Self, BloomFilterError> {
        // Validate the configuration now so flushes cannot fail later.
        let empty_filter = BloomFilter::new(bloom_bits, bloom_hashes)?;
        Ok(Self {
            memtable: Memtable::new(),
            runs: Vec::new(),
            hash_of,
            empty_filter,
        })
    }

    /// Insert or replace the live value for `key` in the memtable.
    ///
    /// `entry_bytes` is an opaque caller size estimate that feeds
    /// [`LsmStore::should_flush`].
    pub fn put(&mut self, key: K, value: V, entry_bytes: usize) {
        self.memtable.put(key, value, entry_bytes);
    }

    /// Record a tombstone for `key` in the memtable, whether or not it
    /// is present anywhere, so the deletion shadows older runs.
    pub fn delete(&mut self, key: K, entry_bytes: usize) {
        self.memtable.delete(key, entry_bytes);
    }

    /// Return the newest live value for `key`.
    ///
    /// The memtable answers first: an entry there, live or tombstone,
    /// ends the lookup. Otherwise runs are tried newest to oldest; a
    /// run whose filter refutes the key is skipped, and a tombstone in
    /// a run ends the lookup with `None`.
    #[must_use]
    pub fn get(&self, key: &K) -> Option<&V> {
        if let Some(entry) = self.memtable.get_entry(key) {
            return entry.as_ref();
        }
        let hash = (self.hash_of)(key);
        for run in self.runs.iter().rev() {
            if !run.bloom.may_contain_hash(hash) {
                continue;
            }
            if let Ok(index) = run.entries.binary_search_by(|(stored, _)| stored.cmp(key)) {
                return run.entries.get(index).and_then(|(_, value)| value.as_ref());
            }
        }
        None
    }

    /// Freeze the memtable into a new newest run and start an empty one.
    ///
    /// Flushing an untouched memtable adds no run. The run's filter
    /// records every key, tombstones included, so a deleted key is
    /// never refuted by the filter and skipped past its tombstone.
    pub fn flush(&mut self) {
        let frozen = std::mem::take(&mut self.memtable).freeze();
        if frozen.is_empty() {
            return;
        }
        let bloom = self.filter_for(&frozen);
        self.runs.push(Run {
            entries: frozen,
            bloom,
        });
    }

    /// Merge every run into one, keeping the newest entry per key.
    ///
    /// Tombstones are dropped from the result: all runs are merged, so
    /// nothing older remains for a tombstone to shadow. The memtable
    /// is not part of the merge and keeps shadowing the merged run.
    /// With no surviving live entry the store ends with no runs.
    pub fn compact(&mut self) {
        if self.runs.is_empty() {
            return;
        }
        let runs = std::mem::take(&mut self.runs);
        let mut newest: BTreeMap<K, Option<V>> = BTreeMap::new();
        for run in runs.into_iter().rev() {
            for (key, value) in run.entries {
                newest.entry(key).or_insert(value);
            }
        }
        let entries: Vec<(K, Option<V>)> = newest
            .into_iter()
            .filter(|(_, value)| value.is_some())
            .collect();
        if entries.is_empty() {
            return;
        }
        let bloom = self.filter_for(&entries);
        self.runs.push(Run { entries, bloom });
    }

    /// Return how many flushed runs the store holds, memtable excluded.
    #[must_use]
    pub fn run_count(&self) -> usize {
        self.runs.len()
    }

    /// Return whether the memtable's byte estimate reached `byte_limit`.
    #[must_use]
    pub fn should_flush(&self, byte_limit: usize) -> bool {
        self.memtable.should_flush(byte_limit)
    }

    /// Return the memtable's current byte estimate.
    #[must_use]
    pub fn memtable_bytes(&self) -> usize {
        self.memtable.estimated_bytes()
    }

    /// Build a filter over the entry keys under the store's configuration.
    fn filter_for(&self, entries: &[(K, Option<V>)]) -> BloomFilter {
        let mut bloom = self.empty_filter.clone();
        for (key, _) in entries {
            bloom.insert_hash((self.hash_of)(key));
        }
        bloom
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zero_filter_sizes_are_rejected() {
        assert_eq!(
            LsmStore::<u64, u64>::new(|key| *key, 0, 3).err(),
            Some(BloomFilterError::ZeroBitCount)
        );
        assert_eq!(
            LsmStore::<u64, u64>::new(|key| *key, 64, 0).err(),
            Some(BloomFilterError::ZeroHashCount)
        );
    }

    #[test]
    fn memtable_write_shadows_flushed_run() {
        let mut lsm = store();
        lsm.put(1, "old", 1);
        lsm.flush();
        lsm.put(1, "new", 1);
        assert_eq!(lsm.get(&1), Some(&"new"));
        lsm.delete(1, 1);
        assert_eq!(lsm.get(&1), None);
        assert_eq!(lsm.get(&99), None);
    }

    #[test]
    fn flushed_tombstone_stops_lookup_before_older_runs() {
        let mut lsm = store();
        lsm.put(7, "seven", 1);
        lsm.flush();
        lsm.delete(7, 1);
        lsm.flush();
        assert_eq!(lsm.run_count(), 2);
        assert_eq!(lsm.get(&7), None);
    }

    #[test]
    fn newest_run_wins_over_older_runs() {
        let mut lsm = store();
        lsm.put(2, "first", 1);
        lsm.put(3, "kept", 1);
        lsm.flush();
        lsm.put(2, "second", 1);
        lsm.flush();
        assert_eq!(lsm.get(&2), Some(&"second"));
        assert_eq!(lsm.get(&3), Some(&"kept"));
    }

    #[test]
    fn flushing_an_untouched_memtable_adds_no_run() {
        let mut lsm = store();
        lsm.flush();
        assert_eq!(lsm.run_count(), 0);
        lsm.put(1, "one", 1);
        lsm.flush();
        lsm.flush();
        assert_eq!(lsm.run_count(), 1);
        assert_eq!(lsm.get(&1), Some(&"one"));
    }

    #[test]
    fn compaction_merges_runs_and_drops_tombstones() {
        let mut lsm = store();
        lsm.put(1, "one", 1);
        lsm.put(2, "two", 1);
        lsm.flush();
        lsm.delete(1, 1);
        lsm.put(2, "two-new", 1);
        lsm.put(3, "three", 1);
        lsm.flush();
        lsm.compact();
        assert_eq!(lsm.run_count(), 1);
        assert_eq!(lsm.get(&1), None);
        assert_eq!(lsm.get(&2), Some(&"two-new"));
        assert_eq!(lsm.get(&3), Some(&"three"));
    }

    #[test]
    fn compaction_leaves_the_memtable_shadowing_the_merged_run() {
        let mut lsm = store();
        lsm.put(5, "five", 1);
        lsm.flush();
        lsm.delete(5, 1);
        lsm.compact();
        assert_eq!(lsm.run_count(), 1);
        assert_eq!(lsm.get(&5), None);
        lsm.flush();
        lsm.compact();
        assert_eq!(lsm.run_count(), 0);
        assert_eq!(lsm.get(&5), None);
    }

    #[test]
    fn should_flush_delegates_to_the_memtable_estimate() {
        let mut lsm = store();
        assert!(!lsm.should_flush(10));
        lsm.put(1, "one", 6);
        lsm.put(2, "two", 4);
        assert_eq!(lsm.memtable_bytes(), 10);
        assert!(lsm.should_flush(10));
        lsm.flush();
        assert_eq!(lsm.memtable_bytes(), 0);
    }

    fn store() -> LsmStore<u64, &'static str> {
        LsmStore::new(|key: &u64| key.wrapping_mul(0x9E37_79B9_7F4A_7C15), 4096, 3)
            .expect("valid filter config")
    }
}
