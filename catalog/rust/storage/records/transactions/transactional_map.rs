//! A small in-memory map with one clone-on-begin transaction level.

use std::collections::HashMap;
use std::error::Error;
use std::fmt;
use std::hash::Hash;

/// `begin` was called while a transaction was already open.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct AlreadyInTransaction;

impl fmt::Display for AlreadyInTransaction {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("a transaction is already open")
    }
}

impl Error for AlreadyInTransaction {}

/// `commit` or `rollback` was called with no transaction open.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct NoTransaction;

impl fmt::Display for NoTransaction {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("no transaction is open")
    }
}

impl Error for NoTransaction {}

/// A map whose writes can be staged in a working copy and then committed or discarded.
///
/// `begin` clones the whole committed map, so a transaction costs O(n) time and memory in
/// the number of committed entries; this suits small maps, not large stores. Outside a
/// transaction, writes apply directly to the committed map.
#[derive(Clone, Debug)]
pub struct TransactionalMap<K, V> {
    committed: HashMap<K, V>,
    working: Option<HashMap<K, V>>,
}

impl<K, V> Default for TransactionalMap<K, V> {
    fn default() -> Self {
        Self {
            committed: HashMap::new(),
            working: None,
        }
    }
}

impl<K: Eq + Hash + Clone, V: Clone> TransactionalMap<K, V> {
    /// Creates an empty map with no transaction open.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Opens a transaction by cloning the committed map as the working copy.
    ///
    /// # Errors
    ///
    /// Returns [`AlreadyInTransaction`] when a transaction is already open.
    pub fn begin(&mut self) -> Result<(), AlreadyInTransaction> {
        if self.working.is_some() {
            return Err(AlreadyInTransaction);
        }
        self.working = Some(self.committed.clone());
        Ok(())
    }

    /// Makes the working copy the committed map and closes the transaction.
    ///
    /// # Errors
    ///
    /// Returns [`NoTransaction`] when no transaction is open.
    pub fn commit(&mut self) -> Result<(), NoTransaction> {
        let Some(working) = self.working.take() else {
            return Err(NoTransaction);
        };
        self.committed = working;
        Ok(())
    }

    /// Discards the working copy and closes the transaction.
    ///
    /// # Errors
    ///
    /// Returns [`NoTransaction`] when no transaction is open.
    pub fn rollback(&mut self) -> Result<(), NoTransaction> {
        if self.working.take().is_none() {
            return Err(NoTransaction);
        }
        Ok(())
    }

    /// Returns whether a transaction is open.
    #[must_use]
    pub fn in_transaction(&self) -> bool {
        self.working.is_some()
    }

    /// Inserts into the working copy in a transaction, else into the committed map.
    /// Returns the previous value for the key, if any.
    pub fn insert(&mut self, key: K, value: V) -> Option<V> {
        self.active_mut().insert(key, value)
    }

    /// Removes from the working copy in a transaction, else from the committed map.
    /// Returns the removed value, if the key was present.
    pub fn remove(&mut self, key: &K) -> Option<V> {
        self.active_mut().remove(key)
    }

    /// Reads the working copy in a transaction (read-your-writes), else the committed map.
    #[must_use]
    pub fn get(&self, key: &K) -> Option<&V> {
        self.active().get(key)
    }

    /// Returns the entry count of the working copy in a transaction, else of the committed map.
    #[must_use]
    pub fn len(&self) -> usize {
        self.active().len()
    }

    /// Returns whether the active map (see [`TransactionalMap::len`]) is empty.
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
        self.working.as_ref().unwrap_or(&self.committed)
    }

    fn active_mut(&mut self) -> &mut HashMap<K, V> {
        self.working.as_mut().unwrap_or(&mut self.committed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writes_outside_transaction_apply_directly() {
        let mut map = TransactionalMap::new();
        assert_eq!(map.insert("a", 1), None);
        assert_eq!(map.insert("a", 2), Some(1));
        assert_eq!(map.get(&"a"), Some(&2));
        assert_eq!(map.len(), 1);
        assert_eq!(map.committed_len(), 1);
        assert!(!map.in_transaction());
        assert_eq!(map.remove(&"a"), Some(2));
        assert!(map.is_empty());
    }

    #[test]
    fn transaction_reads_its_own_writes_before_commit() {
        let mut map = TransactionalMap::new();
        map.insert("a", 1);
        map.begin().expect("open transaction");
        map.insert("b", 2);
        map.insert("a", 10);
        assert_eq!(map.get(&"a"), Some(&10));
        assert_eq!(map.get(&"b"), Some(&2));
        assert_eq!(map.len(), 2);
        assert_eq!(map.committed_len(), 1);
    }

    #[test]
    fn commit_makes_working_copy_committed() {
        let mut map = TransactionalMap::new();
        map.insert("a", 1);
        map.begin().expect("open transaction");
        assert_eq!(map.remove(&"a"), Some(1));
        map.insert("c", 3);
        map.commit().expect("commit transaction");
        assert!(!map.in_transaction());
        assert_eq!(map.get(&"a"), None);
        assert_eq!(map.get(&"c"), Some(&3));
        assert_eq!(map.committed_len(), 1);
    }

    #[test]
    fn rollback_discards_working_copy() {
        let mut map = TransactionalMap::new();
        map.insert("a", 1);
        map.begin().expect("open transaction");
        map.insert("a", 99);
        map.insert("b", 2);
        map.rollback().expect("roll back transaction");
        assert_eq!(map.get(&"a"), Some(&1));
        assert_eq!(map.get(&"b"), None);
        assert_eq!(map.len(), 1);
    }

    #[test]
    fn nested_begin_commit_and_rollback_without_transaction_fail() {
        let mut map: TransactionalMap<&str, i32> = TransactionalMap::default();
        assert_eq!(map.commit(), Err(NoTransaction));
        assert_eq!(map.rollback(), Err(NoTransaction));
        map.begin().expect("open transaction");
        assert_eq!(map.begin(), Err(AlreadyInTransaction));
        assert!(map.in_transaction());
        map.rollback().expect("roll back transaction");
        assert_eq!(
            AlreadyInTransaction.to_string(),
            "a transaction is already open"
        );
        assert_eq!(NoTransaction.to_string(), "no transaction is open");
    }

    #[test]
    fn second_transaction_sees_first_committed_state() {
        let mut map = TransactionalMap::new();
        map.begin().expect("open first transaction");
        map.insert(7, "seven");
        map.commit().expect("commit first transaction");
        map.begin().expect("open second transaction");
        assert_eq!(map.get(&7), Some(&"seven"));
        map.rollback().expect("roll back second transaction");
        assert_eq!(map.get(&7), Some(&"seven"));
    }
}
