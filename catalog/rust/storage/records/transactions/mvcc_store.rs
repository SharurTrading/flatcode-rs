//! Snapshot-isolated multi-version key-value store with validated commits.

use std::collections::{HashMap, HashSet};
use std::hash::Hash;

/// A commit that lost validation; carries the transaction back for retry.
#[derive(Debug)]
pub struct Conflict<K, V> {
    /// The rejected transaction, unchanged, ready to re-read and retry
    /// against a fresh snapshot or to discard.
    pub tx: MvccTransaction<K, V>,
}

/// One optimistic transaction over a cloned snapshot of the store.
///
/// The transaction owns its snapshot: every key's visible value at
/// [`MvccTransaction::snapshot_version`] is materialized when the
/// transaction begins, which suits small maps and keeps the
/// transaction free of borrows. Reads of snapshot keys are recorded,
/// reads of the transaction's own writes are not. Commit validation
/// rejects the transaction when any read or written key gained a store
/// version newer than the snapshot — including blind writes, so two
/// transactions cannot silently overwrite each other.
#[derive(Clone, Debug)]
pub struct MvccTransaction<K, V> {
    snapshot_version: u64,
    /// Visible value per key at the snapshot; `None` is a tombstone or
    /// a key the store has since garbage-collected down to one.
    snapshot: HashMap<K, Option<V>>,
    read_set: HashSet<K>,
    write_set: HashMap<K, Option<V>>,
}

impl<K: Eq + Hash, V: PartialEq> PartialEq for MvccTransaction<K, V> {
    fn eq(&self, other: &Self) -> bool {
        self.snapshot_version == other.snapshot_version
            && self.snapshot == other.snapshot
            && self.read_set == other.read_set
            && self.write_set == other.write_set
    }
}

impl<K: Eq + Hash + Clone, V: Clone> MvccTransaction<K, V> {
    /// Return the store version this transaction reads from.
    #[must_use]
    pub const fn snapshot_version(&self) -> u64 {
        self.snapshot_version
    }

    /// Read `key`: the transaction's own write wins, else the snapshot.
    ///
    /// Snapshot reads are recorded for commit validation; reading a
    /// key this transaction already wrote is not recorded, because the
    /// write set is validated anyway.
    pub fn get(&mut self, key: &K) -> Option<&V> {
        if let Some(written) = self.write_set.get(key) {
            return written.as_ref();
        }
        self.read_set.insert(key.clone());
        self.snapshot.get(key).and_then(Option::as_ref)
    }

    /// Stage a write of `value` at `key`.
    pub fn put(&mut self, key: K, value: V) {
        self.write_set.insert(key, Some(value));
    }

    /// Stage a deletion of `key`, whether or not it is present.
    pub fn delete(&mut self, key: K) {
        self.write_set.insert(key, None);
    }

    /// Return whether `key` has a staged write or deletion.
    #[must_use]
    pub fn has_write(&self, key: &K) -> bool {
        self.write_set.contains_key(key)
    }
}

/// Versioned key-value store handing out snapshot transactions.
///
/// Each key keeps its committed versions in ascending commit order;
/// the global version starts at zero and advances by one per
/// successful write transaction. Old versions stay readable through
/// [`MvccStore::get_at`] until [`MvccStore::gc`] drops the ones no
/// live snapshot can still need. Single-owner and allocation-heavy by
/// design: beginning a transaction clones the visible map, so this
/// suits small records where correctness, not throughput, is the risk.
///
/// ```
/// use app_components::mvcc_store::MvccStore;
/// let mut store = MvccStore::new();
/// let mut tx = store.begin();
/// tx.put("a", 1);
/// assert_eq!(store.commit(tx).map_err(|c| c.tx), Ok(1));
/// let mut first = store.begin();
/// let mut second = store.begin();
/// first.put("a", 2);
/// assert_eq!(store.commit(first).map_err(|c| c.tx), Ok(2));
/// assert_eq!(second.get(&"a"), Some(&1));
/// second.put("a", 3);
/// assert!(store.commit(second).is_err());
/// ```
#[derive(Debug)]
pub struct MvccStore<K, V> {
    /// Committed versions per key, ascending by commit version.
    versions: HashMap<K, Vec<(u64, Option<V>)>>,
    global_version: u64,
}

impl<K: Eq + Hash + Clone, V: Clone> Default for MvccStore<K, V> {
    fn default() -> Self {
        Self::new()
    }
}

impl<K: Eq + Hash + Clone, V: Clone> MvccStore<K, V> {
    /// Create an empty store at global version zero.
    #[must_use]
    pub fn new() -> Self {
        Self {
            versions: HashMap::new(),
            global_version: 0,
        }
    }

    /// Return the newest committed version; zero means nothing committed.
    #[must_use]
    pub const fn current_version(&self) -> u64 {
        self.global_version
    }

    /// Begin a transaction reading the current committed state.
    ///
    /// The visible value of every key is cloned into the transaction.
    #[must_use]
    pub fn begin(&self) -> MvccTransaction<K, V> {
        let snapshot = self
            .versions
            .iter()
            .map(|(key, history)| {
                let visible = history.last().and_then(|(_, value)| value.clone());
                (key.clone(), visible)
            })
            .collect();
        MvccTransaction {
            snapshot_version: self.global_version,
            snapshot,
            read_set: HashSet::new(),
            write_set: HashMap::new(),
        }
    }

    /// Validate and commit `tx`, returning the new global version.
    ///
    /// Validation fails when any key the transaction read from its
    /// snapshot or staged a write for has a committed version newer
    /// than the snapshot; the transaction comes back inside
    /// [`Conflict`] for retry. A transaction with no writes changes
    /// nothing and returns the current version without advancing it.
    ///
    /// # Errors
    /// Returns [`Conflict`] carrying the transaction when validation fails.
    // Returning the transaction for retry is the point; boxing it would
    // only move the same owned maps behind a pointer.
    #[allow(clippy::result_large_err)]
    pub fn commit(&mut self, tx: MvccTransaction<K, V>) -> Result<u64, Conflict<K, V>> {
        let snapshot_version = tx.snapshot_version;
        let conflicted = tx.read_set.iter().chain(tx.write_set.keys()).any(|key| {
            self.latest_version(key)
                .is_some_and(|v| v > snapshot_version)
        });
        if conflicted {
            return Err(Conflict { tx });
        }
        if tx.write_set.is_empty() {
            return Ok(self.global_version);
        }
        self.global_version = self.global_version.saturating_add(1);
        let version = self.global_version;
        for (key, value) in tx.write_set {
            self.versions.entry(key).or_default().push((version, value));
        }
        Ok(version)
    }

    /// Return the value of `key` as of `version`: its newest committed
    /// version at or below `version`, with tombstones reading as absent.
    #[must_use]
    pub fn get_at(&self, key: &K, version: u64) -> Option<&V> {
        self.versions
            .get(key)?
            .iter()
            .rev()
            .find(|(committed, _)| *committed <= version)
            .and_then(|(_, value)| value.as_ref())
    }

    /// Return the current committed value of `key`.
    #[must_use]
    pub fn get(&self, key: &K) -> Option<&V> {
        self.get_at(key, self.global_version)
    }

    /// Drop versions no snapshot at or after `oldest_needed_version` can read.
    ///
    /// Per key, the newest version at or below `oldest_needed_version`
    /// is kept (so reads exactly at that version still work, tombstone
    /// included) along with every newer version; older ones are dropped.
    pub fn gc(&mut self, oldest_needed_version: u64) {
        for history in self.versions.values_mut() {
            if let Some(base) = history
                .iter()
                .rposition(|(committed, _)| *committed <= oldest_needed_version)
            {
                history.drain(..base);
            }
        }
    }

    /// Return how many committed versions of `key` are retained.
    #[must_use]
    pub fn stored_versions(&self, key: &K) -> usize {
        self.versions.get(key).map_or(0, Vec::len)
    }

    /// Return the newest committed version of `key`, if it has any.
    fn latest_version(&self, key: &K) -> Option<u64> {
        self.versions
            .get(key)
            .and_then(|history| history.last())
            .map(|(committed, _)| *committed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn commit_assigns_increasing_versions_and_reads_back() {
        let mut store = seeded();
        assert_eq!(store.current_version(), 1);
        assert_eq!(store.get(&"a"), Some(&1));
        let mut tx = store.begin();
        tx.put("a", 10);
        assert_eq!(store.commit(tx).map_err(|c| c.tx), Ok(2));
        assert_eq!(store.get(&"a"), Some(&10));
        assert_eq!(store.get_at(&"a", 1), Some(&1));
        assert_eq!(store.get_at(&"a", 0), None);
    }

    #[test]
    fn snapshot_reads_ignore_later_commits() {
        let mut store = seeded();
        let mut reader = store.begin();
        let mut writer = store.begin();
        writer.put("a", 99);
        store
            .commit(writer)
            .map_err(|c| c.tx)
            .expect("writer commits");
        assert_eq!(reader.get(&"a"), Some(&1));
        assert_eq!(reader.snapshot_version(), 1);
    }

    #[test]
    fn stale_read_set_conflicts_and_returns_the_transaction() {
        let mut store = seeded();
        let mut stale = store.begin();
        assert_eq!(stale.get(&"a"), Some(&1));
        let mut other = store.begin();
        other.put("a", 5);
        store
            .commit(other)
            .map_err(|c| c.tx)
            .expect("other commits");
        stale.put("b", 6);
        let conflict = store.commit(stale).expect_err("stale read conflicts");
        assert_eq!(conflict.tx.snapshot_version(), 1);
        assert!(conflict.tx.has_write(&"b"));
        assert_eq!(store.get(&"b"), Some(&2));
    }

    #[test]
    fn blind_write_write_conflict_is_detected() {
        let mut store = seeded();
        let mut first = store.begin();
        let mut second = store.begin();
        first.put("a", 2);
        second.put("a", 3);
        store
            .commit(first)
            .map_err(|c| c.tx)
            .expect("first commits");
        assert!(store.commit(second).is_err());
        assert_eq!(store.get(&"a"), Some(&2));
    }

    #[test]
    fn disjoint_transactions_both_commit() {
        let mut store = seeded();
        let mut one = store.begin();
        let mut two = store.begin();
        assert_eq!(one.get(&"a"), Some(&1));
        one.put("a", 11);
        two.put("c", 3);
        store.commit(one).map_err(|c| c.tx).expect("one commits");
        assert_eq!(store.commit(two).map_err(|c| c.tx), Ok(3));
        assert_eq!(store.get(&"c"), Some(&3));
    }

    #[test]
    fn read_only_commit_keeps_the_global_version() {
        let mut store = seeded();
        let mut reader = store.begin();
        assert_eq!(reader.get(&"a"), Some(&1));
        assert_eq!(store.commit(reader).map_err(|c| c.tx), Ok(1));
        assert_eq!(store.current_version(), 1);
        let empty = store.begin();
        assert_eq!(store.commit(empty).map_err(|c| c.tx), Ok(1));
    }

    #[test]
    fn delete_commits_a_tombstone_older_versions_survive() {
        let mut store = seeded();
        let mut tx = store.begin();
        tx.delete("a");
        assert_eq!(tx.get(&"a"), None);
        store.commit(tx).map_err(|c| c.tx).expect("delete commits");
        assert_eq!(store.get(&"a"), None);
        assert_eq!(store.get_at(&"a", 1), Some(&1));
        assert_eq!(store.stored_versions(&"a"), 2);
    }

    #[test]
    fn gc_keeps_the_snapshot_base_and_newer_versions() {
        let mut store = seeded();
        for value in [10, 20, 30] {
            let mut tx = store.begin();
            tx.put("a", value);
            store.commit(tx).map_err(|c| c.tx).expect("bump a");
        }
        assert_eq!(store.stored_versions(&"a"), 4);
        store.gc(3);
        // Versions 3 (value 20, the newest <= 3) and 4 survive.
        assert_eq!(store.stored_versions(&"a"), 2);
        assert_eq!(store.get_at(&"a", 3), Some(&20));
        assert_eq!(store.get_at(&"a", 4), Some(&30));
        assert_eq!(store.get_at(&"a", 2), None);
        assert_eq!(MvccStore::<&str, i64>::default().current_version(), 0);
    }

    fn seeded() -> MvccStore<&'static str, i64> {
        let mut store = MvccStore::new();
        let mut tx = store.begin();
        tx.put("a", 1);
        tx.put("b", 2);
        store.commit(tx).map_err(|c| c.tx).expect("seed commit");
        store
    }
}
