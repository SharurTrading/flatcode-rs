//! A transactional record map that publishes committed changes to a feed.

use crate::change_feed::{ChangeFeed, ZeroCapacity};
use crate::transactional_map::{AlreadyInTransaction, NoTransaction, TransactionalMap};
use std::hash::Hash;

/// One change to a record, as published to a [`Repository`] change feed.
#[derive(Clone, Debug, PartialEq)]
pub enum RecordChange<K, V> {
    /// A key that was absent received a value.
    Inserted {
        /// The inserted key.
        key: K,
        /// The inserted value.
        value: V,
    },
    /// A key that was present received a new value.
    Updated {
        /// The updated key.
        key: K,
        /// The value visible immediately before the update.
        old: V,
        /// The value written by the update.
        new: V,
    },
    /// A key that was present was removed.
    Deleted {
        /// The deleted key.
        key: K,
        /// The value removed with the key.
        old: V,
    },
}

/// Records in a transactional map, with every committed mutation published as a change.
///
/// Outside a transaction a mutation publishes immediately. Inside a transaction the
/// changes are staged in call order and published, in that same order, only when the
/// transaction commits; a rollback discards them. Staged changes are not coalesced:
/// two updates to one key inside a transaction publish two [`RecordChange::Updated`]
/// entries, each carrying the value visible at that point (read-your-writes), so a
/// feed reader can replay the exact mutation sequence.
///
/// An `insert` of a value equal to the current one still counts as an update,
/// because `V` is not required to implement `PartialEq`; callers that care about
/// no-op writes must compare before inserting. Removing an absent key publishes
/// nothing.
///
/// ```
/// use app_components::repository::Repository;
/// use app_components::repository::RecordChange;
/// let mut records = Repository::new(8)?;
/// records.insert("a", 1);
/// records.begin()?;
/// records.insert("a", 2);
/// assert_eq!(records.changes().len(), 1);
/// records.commit()?;
/// let batch = records.changes().read_since(0, 8);
/// assert_eq!(
///     batch.entries()[1].1,
///     &RecordChange::Updated { key: "a", old: 1, new: 2 }
/// );
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug)]
pub struct Repository<K, V> {
    map: TransactionalMap<K, V>,
    feed: ChangeFeed<RecordChange<K, V>>,
    staged: Vec<RecordChange<K, V>>,
}

impl<K: Eq + Hash + Clone, V: Clone> Repository<K, V> {
    /// Creates an empty repository whose feed retains `feed_capacity` changes.
    ///
    /// # Errors
    ///
    /// Returns [`ZeroCapacity`] when `feed_capacity` is zero.
    pub fn new(feed_capacity: usize) -> Result<Self, ZeroCapacity> {
        Ok(Self {
            map: TransactionalMap::new(),
            feed: ChangeFeed::new(feed_capacity)?,
            staged: Vec::new(),
        })
    }

    /// Inserts a value and returns the previous visible value, if any.
    ///
    /// Publishes [`RecordChange::Inserted`] for a new key and
    /// [`RecordChange::Updated`] for an existing key, immediately outside a
    /// transaction and on commit inside one.
    pub fn insert(&mut self, key: K, value: V) -> Option<V> {
        let previous = self.map.insert(key.clone(), value.clone());
        let change = match &previous {
            Some(old) => RecordChange::Updated {
                key,
                old: old.clone(),
                new: value,
            },
            None => RecordChange::Inserted { key, value },
        };
        self.publish(change);
        previous
    }

    /// Removes a key and returns its visible value, if it was present.
    ///
    /// A present key publishes [`RecordChange::Deleted`]; an absent key publishes
    /// nothing and returns `None`.
    pub fn remove(&mut self, key: &K) -> Option<V> {
        let removed = self.map.remove(key)?;
        self.publish(RecordChange::Deleted {
            key: key.clone(),
            old: removed.clone(),
        });
        Some(removed)
    }

    /// Reads the working copy in a transaction (read-your-writes), else committed state.
    #[must_use]
    pub fn get(&self, key: &K) -> Option<&V> {
        self.map.get(key)
    }

    /// Opens a transaction; mutations are staged until [`Repository::commit`].
    ///
    /// # Errors
    ///
    /// Returns [`AlreadyInTransaction`] when a transaction is already open.
    pub fn begin(&mut self) -> Result<(), AlreadyInTransaction> {
        self.map.begin()
    }

    /// Commits the transaction and publishes its staged changes in call order.
    ///
    /// # Errors
    ///
    /// Returns [`NoTransaction`] when no transaction is open; nothing is published.
    pub fn commit(&mut self) -> Result<(), NoTransaction> {
        self.map.commit()?;
        for change in std::mem::take(&mut self.staged) {
            let _ = self.feed.publish(change);
        }
        Ok(())
    }

    /// Discards the transaction and its staged changes; nothing is published.
    ///
    /// # Errors
    ///
    /// Returns [`NoTransaction`] when no transaction is open.
    pub fn rollback(&mut self) -> Result<(), NoTransaction> {
        self.map.rollback()?;
        self.staged.clear();
        Ok(())
    }

    /// Borrows changes staged by the open transaction in mutation order.
    /// The slice is empty outside a transaction and is independent of feed capacity.
    #[must_use]
    pub fn staged_changes(&self) -> &[RecordChange<K, V>] {
        &self.staged
    }

    /// Returns the feed of committed changes, oldest retained first by sequence.
    #[must_use]
    pub const fn changes(&self) -> &ChangeFeed<RecordChange<K, V>> {
        &self.feed
    }

    /// Returns the number of records in the working copy in a transaction, else committed.
    #[must_use]
    pub fn len(&self) -> usize {
        self.map.len()
    }

    /// Returns whether the active view (see [`Repository::len`]) holds no records.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.map.is_empty()
    }

    /// Returns whether a transaction is open.
    #[must_use]
    pub fn in_transaction(&self) -> bool {
        self.map.in_transaction()
    }

    fn publish(&mut self, change: RecordChange<K, V>) {
        if self.map.in_transaction() {
            self.staged.push(change);
        } else {
            let _ = self.feed.publish(change);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zero_feed_capacity_is_rejected() {
        assert!(matches!(Repository::<&str, i32>::new(0), Err(ZeroCapacity)));
    }

    #[test]
    fn writes_outside_a_transaction_publish_immediately_in_order() {
        let mut repository = Repository::new(8).expect("positive capacity");
        assert_eq!(repository.insert("a", 1), None);
        assert_eq!(repository.insert("a", 2), Some(1));
        assert_eq!(repository.remove(&"a"), Some(2));
        assert_eq!(repository.len(), 0);
        assert!(repository.is_empty());
        assert_eq!(
            changes_of(&repository),
            [
                (1, RecordChange::Inserted { key: "a", value: 1 }),
                (
                    2,
                    RecordChange::Updated {
                        key: "a",
                        old: 1,
                        new: 2
                    }
                ),
                (3, RecordChange::Deleted { key: "a", old: 2 }),
            ]
        );
    }

    #[test]
    fn transaction_publishes_only_at_commit_in_call_order() {
        let mut repository = Repository::new(8).expect("positive capacity");
        repository.insert("a", 1);
        repository.begin().expect("open transaction");
        repository.insert("b", 2);
        repository.insert("a", 3);
        assert_eq!(repository.changes().len(), 1);
        repository.commit().expect("commit transaction");
        assert_eq!(
            changes_of(&repository),
            [
                (1, RecordChange::Inserted { key: "a", value: 1 }),
                (2, RecordChange::Inserted { key: "b", value: 2 }),
                (
                    3,
                    RecordChange::Updated {
                        key: "a",
                        old: 1,
                        new: 3
                    }
                ),
            ]
        );
        assert_eq!(repository.get(&"a"), Some(&3));
        assert_eq!(repository.len(), 2);
    }

    #[test]
    fn rollback_publishes_nothing_and_restores_values() {
        let mut repository = Repository::new(8).expect("positive capacity");
        repository.insert("a", 1);
        repository.begin().expect("open transaction");
        repository.insert("a", 9);
        repository.remove(&"a");
        repository.rollback().expect("roll back transaction");
        assert_eq!(repository.get(&"a"), Some(&1));
        assert_eq!(
            changes_of(&repository),
            [(1, RecordChange::Inserted { key: "a", value: 1 })]
        );
    }

    #[test]
    fn deleting_an_absent_key_publishes_nothing() {
        let mut repository = Repository::new(8).expect("positive capacity");
        assert_eq!(repository.remove(&"missing"), None);
        repository.begin().expect("open transaction");
        assert_eq!(repository.remove(&"missing"), None);
        repository.commit().expect("commit transaction");
        assert!(repository.changes().is_empty());
        assert_eq!(changes_of(&repository), []);
    }

    #[test]
    fn read_your_writes_supplies_old_values_inside_a_transaction() {
        let mut repository = Repository::new(8).expect("positive capacity");
        repository.begin().expect("open transaction");
        assert_eq!(repository.insert("a", 1), None);
        assert_eq!(repository.insert("a", 2), Some(1));
        assert_eq!(repository.insert("a", 2), Some(2));
        assert_eq!(repository.remove(&"a"), Some(2));
        repository.commit().expect("commit transaction");
        assert_eq!(
            changes_of(&repository),
            [
                (1, RecordChange::Inserted { key: "a", value: 1 }),
                (
                    2,
                    RecordChange::Updated {
                        key: "a",
                        old: 1,
                        new: 2
                    }
                ),
                (
                    3,
                    RecordChange::Updated {
                        key: "a",
                        old: 2,
                        new: 2
                    }
                ),
                (4, RecordChange::Deleted { key: "a", old: 2 }),
            ]
        );
    }

    #[test]
    fn transaction_state_errors_leave_the_feed_unchanged() {
        let mut repository = Repository::new(8).expect("positive capacity");
        assert_eq!(repository.commit(), Err(NoTransaction));
        assert_eq!(repository.rollback(), Err(NoTransaction));
        repository.begin().expect("open transaction");
        assert_eq!(repository.begin(), Err(AlreadyInTransaction));
        repository.insert("a", 1);
        repository.rollback().expect("roll back transaction");
        assert!(!repository.in_transaction());
        assert!(repository.changes().is_empty());
    }

    fn changes_of(
        repository: &Repository<&'static str, i32>,
    ) -> Vec<(u64, RecordChange<&'static str, i32>)> {
        repository
            .changes()
            .read_since(0, 16)
            .entries()
            .iter()
            .map(|(sequence, change)| (*sequence, (*change).clone()))
            .collect()
    }
}
