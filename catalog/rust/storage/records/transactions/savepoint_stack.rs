//! A small in-memory map with a transaction plus a stack of savepoints.

use std::collections::HashMap;
use std::error::Error;
use std::fmt;
use std::hash::Hash;

/// Identifies one savepoint in creation order, for caller bookkeeping; rollback and
/// release always act on the newest savepoint on the stack.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct SavepointId(u64);

impl SavepointId {
    /// Returns the creation-order number, starting at 1.
    #[must_use]
    pub fn get(self) -> u64 {
        self.0
    }
}

/// A savepoint-stack operation that the current depth does not allow.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum SavepointError {
    /// `begin` was called while a transaction was already open.
    AlreadyInTransaction,
    /// The operation needs an open transaction and none is open.
    NoTransaction,
    /// The operation needs a savepoint above the transaction base and none exists.
    NoSavepoint,
    /// `commit` was called while savepoints were still open above the base.
    SavepointsOpen {
        /// Current stack depth; commit requires exactly 1.
        depth: usize,
    },
}

impl fmt::Display for SavepointError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::AlreadyInTransaction => formatter.write_str("a transaction is already open"),
            Self::NoTransaction => formatter.write_str("no transaction is open"),
            Self::NoSavepoint => formatter.write_str("no savepoint is open"),
            Self::SavepointsOpen { depth } => {
                write!(formatter, "savepoints are still open at depth {depth}")
            }
        }
    }
}

impl Error for SavepointError {}

/// A map with nested savepoints, the multi-level sibling of `TransactionalMap`.
///
/// State is a committed map plus a stack of snapshots: `begin` pushes a clone of the
/// committed map as the transaction base, and each `savepoint` pushes a clone of the
/// current top. Reads and writes always act on the top snapshot (or the committed map
/// when no transaction is open), so rolling back to a savepoint is discarding the top,
/// and releasing a savepoint is discarding the snapshot below the top so the top's
/// state survives. Every snapshot clones the whole map, so cost is O(n) per snapshot
/// in the number of entries; this suits small maps, not large stores.
#[derive(Clone, Debug)]
pub struct SavepointMap<K, V> {
    committed: HashMap<K, V>,
    snapshots: Vec<HashMap<K, V>>,
    next_savepoint: u64,
}

impl<K, V> Default for SavepointMap<K, V> {
    fn default() -> Self {
        Self {
            committed: HashMap::new(),
            snapshots: Vec::new(),
            next_savepoint: 1,
        }
    }
}

impl<K: Eq + Hash + Clone, V: Clone> SavepointMap<K, V> {
    /// Creates an empty map with no transaction open.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Opens a transaction by pushing a clone of the committed map.
    ///
    /// # Errors
    ///
    /// Returns [`SavepointError::AlreadyInTransaction`] when one is already open.
    pub fn begin(&mut self) -> Result<(), SavepointError> {
        if !self.snapshots.is_empty() {
            return Err(SavepointError::AlreadyInTransaction);
        }
        self.snapshots.push(self.committed.clone());
        Ok(())
    }

    /// Pushes a clone of the current top snapshot as a new savepoint.
    ///
    /// # Errors
    ///
    /// Returns [`SavepointError::NoTransaction`] when no transaction is open.
    pub fn savepoint(&mut self) -> Result<SavepointId, SavepointError> {
        let Some(top) = self.snapshots.last() else {
            return Err(SavepointError::NoTransaction);
        };
        let snapshot = top.clone();
        self.snapshots.push(snapshot);
        let id = SavepointId(self.next_savepoint);
        self.next_savepoint = self.next_savepoint.saturating_add(1);
        Ok(id)
    }

    /// Discards the top snapshot, restoring the state at the newest savepoint.
    ///
    /// # Errors
    ///
    /// Returns [`SavepointError::NoTransaction`] at depth 0 and
    /// [`SavepointError::NoSavepoint`] at depth 1, where only the transaction base
    /// remains; use [`SavepointMap::full_rollback`] to abandon the transaction.
    pub fn rollback_to_savepoint(&mut self) -> Result<(), SavepointError> {
        match self.snapshots.len() {
            0 => Err(SavepointError::NoTransaction),
            1 => Err(SavepointError::NoSavepoint),
            _ => {
                self.snapshots.pop();
                Ok(())
            }
        }
    }

    /// Keeps the top snapshot's state and discards the snapshot below it, so the
    /// newest savepoint can no longer be rolled back to.
    ///
    /// # Errors
    ///
    /// Returns [`SavepointError::NoTransaction`] at depth 0 and
    /// [`SavepointError::NoSavepoint`] at depth 1.
    pub fn release_savepoint(&mut self) -> Result<(), SavepointError> {
        match self.snapshots.len() {
            0 => Err(SavepointError::NoTransaction),
            1 => Err(SavepointError::NoSavepoint),
            depth => {
                self.snapshots.remove(depth.saturating_sub(2));
                Ok(())
            }
        }
    }

    /// Makes the transaction base the committed map and closes the transaction.
    ///
    /// # Errors
    ///
    /// Returns [`SavepointError::NoTransaction`] at depth 0 and
    /// [`SavepointError::SavepointsOpen`] above depth 1; release or roll back the
    /// open savepoints first.
    pub fn commit(&mut self) -> Result<(), SavepointError> {
        match self.snapshots.len() {
            0 => Err(SavepointError::NoTransaction),
            1 => match self.snapshots.pop() {
                Some(base) => {
                    self.committed = base;
                    Ok(())
                }
                None => Err(SavepointError::NoTransaction),
            },
            depth => Err(SavepointError::SavepointsOpen { depth }),
        }
    }

    /// Discards the whole snapshot stack, abandoning the transaction.
    ///
    /// # Errors
    ///
    /// Returns [`SavepointError::NoTransaction`] when no transaction is open.
    pub fn full_rollback(&mut self) -> Result<(), SavepointError> {
        if self.snapshots.is_empty() {
            return Err(SavepointError::NoTransaction);
        }
        self.snapshots.clear();
        Ok(())
    }

    /// Returns the snapshot stack depth: 0 with no transaction, 1 at the transaction
    /// base, and one more per open savepoint.
    #[must_use]
    pub fn depth(&self) -> usize {
        self.snapshots.len()
    }

    /// Returns whether a transaction is open.
    #[must_use]
    pub fn in_transaction(&self) -> bool {
        !self.snapshots.is_empty()
    }

    /// Inserts into the top snapshot in a transaction, else into the committed map.
    /// Returns the previous value for the key, if any.
    pub fn insert(&mut self, key: K, value: V) -> Option<V> {
        self.active_mut().insert(key, value)
    }

    /// Removes from the top snapshot in a transaction, else from the committed map.
    /// Returns the removed value, if the key was present.
    pub fn remove(&mut self, key: &K) -> Option<V> {
        self.active_mut().remove(key)
    }

    /// Reads the top snapshot in a transaction (read-your-writes), else the committed map.
    #[must_use]
    pub fn get(&self, key: &K) -> Option<&V> {
        self.active().get(key)
    }

    /// Returns the entry count of the active map (top snapshot or committed map).
    #[must_use]
    pub fn len(&self) -> usize {
        self.active().len()
    }

    /// Returns whether the active map is empty.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.active().is_empty()
    }

    /// Returns the entry count of the committed map, ignoring any open transaction.
    #[must_use]
    pub fn committed_len(&self) -> usize {
        self.committed.len()
    }

    fn active(&self) -> &HashMap<K, V> {
        self.snapshots.last().unwrap_or(&self.committed)
    }

    fn active_mut(&mut self) -> &mut HashMap<K, V> {
        self.snapshots.last_mut().unwrap_or(&mut self.committed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn begin_commit_round_trip_at_depth_one() {
        let mut map = SavepointMap::new();
        map.insert("a", 1);
        map.begin().expect("open transaction");
        assert_eq!(map.depth(), 1);
        map.insert("b", 2);
        assert_eq!(map.committed_len(), 1);
        map.commit().expect("commit at depth one");
        assert_eq!(map.depth(), 0);
        assert_eq!(map.get(&"b"), Some(&2));
        assert_eq!(map.committed_len(), 2);
    }

    #[test]
    fn rollback_to_savepoint_restores_snapshot_state() {
        let mut map = SavepointMap::new();
        map.begin().expect("open transaction");
        map.insert("a", 1);
        let id = map.savepoint().expect("take savepoint");
        assert_eq!(id.get(), 1);
        map.insert("a", 99);
        map.insert("b", 2);
        map.rollback_to_savepoint().expect("roll back to savepoint");
        assert_eq!(map.depth(), 1);
        assert_eq!(map.get(&"a"), Some(&1));
        assert_eq!(map.get(&"b"), None);
        map.commit().expect("commit after rollback");
        assert_eq!(map.get(&"a"), Some(&1));
    }

    #[test]
    fn release_savepoint_keeps_top_state_and_forgets_the_mark() {
        let mut map = SavepointMap::new();
        map.begin().expect("open transaction");
        map.insert("a", 1);
        map.savepoint().expect("take savepoint");
        map.insert("a", 2);
        map.release_savepoint().expect("release savepoint");
        assert_eq!(map.depth(), 1);
        assert_eq!(map.get(&"a"), Some(&2));
        assert_eq!(
            map.rollback_to_savepoint(),
            Err(SavepointError::NoSavepoint)
        );
        map.commit().expect("commit released state");
        assert_eq!(map.get(&"a"), Some(&2));
    }

    #[test]
    fn nested_savepoints_unwind_one_level_at_a_time() {
        let mut map = SavepointMap::new();
        map.begin().expect("open transaction");
        map.insert("x", 1);
        let first = map.savepoint().expect("first savepoint");
        map.insert("x", 2);
        let second = map.savepoint().expect("second savepoint");
        assert_eq!((first.get(), second.get()), (1, 2));
        map.insert("x", 3);
        assert_eq!(map.depth(), 3);
        map.rollback_to_savepoint().expect("roll back inner");
        assert_eq!(map.get(&"x"), Some(&2));
        map.rollback_to_savepoint().expect("roll back outer");
        assert_eq!(map.get(&"x"), Some(&1));
        map.full_rollback().expect("abandon transaction");
        assert_eq!(map.get(&"x"), None);
        assert!(map.is_empty());
    }

    #[test]
    fn commit_with_open_savepoints_fails_until_released() {
        let mut map: SavepointMap<&str, i32> = SavepointMap::default();
        map.begin().expect("open transaction");
        map.savepoint().expect("take savepoint");
        assert_eq!(
            map.commit(),
            Err(SavepointError::SavepointsOpen { depth: 2 })
        );
        map.release_savepoint().expect("release savepoint");
        map.commit().expect("commit at depth one");
    }

    #[test]
    fn operations_without_a_transaction_fail_by_depth() {
        let mut map: SavepointMap<&str, i32> = SavepointMap::new();
        assert_eq!(map.savepoint(), Err(SavepointError::NoTransaction));
        assert_eq!(map.commit(), Err(SavepointError::NoTransaction));
        assert_eq!(map.full_rollback(), Err(SavepointError::NoTransaction));
        assert_eq!(
            map.rollback_to_savepoint(),
            Err(SavepointError::NoTransaction)
        );
        assert_eq!(map.release_savepoint(), Err(SavepointError::NoTransaction));
        map.begin().expect("open transaction");
        assert_eq!(map.begin(), Err(SavepointError::AlreadyInTransaction));
        assert_eq!(map.release_savepoint(), Err(SavepointError::NoSavepoint));
        assert!(map.in_transaction());
        assert_eq!(
            SavepointError::SavepointsOpen { depth: 3 }.to_string(),
            "savepoints are still open at depth 3"
        );
    }
}
