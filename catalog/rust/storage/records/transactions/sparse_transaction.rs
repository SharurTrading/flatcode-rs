//! Stage edits to individual records under an exclusive borrow.
use std::collections::{HashMap, hash_map::Entry};
use std::hash::{BuildHasher, Hash};

/// A single writer's pending updates and inserts. Dropping the transaction discards them.
///
/// Values must clone into independent snapshots. Shared interior mutations, external
/// effects and panics during commit are outside the rollback guarantee.
#[must_use = "commit to publish staged edits"]
pub struct SparseTransaction<'a, K, V, S> {
    records: &'a mut HashMap<K, V, S>,
    pending: HashMap<K, V>,
}

impl<'a, K: Eq + Hash, V: Clone, S: BuildHasher> SparseTransaction<'a, K, V, S> {
    /// Borrows the store without copying any records.
    pub fn new(records: &'a mut HashMap<K, V, S>) -> Self {
        Self {
            records,
            pending: HashMap::new(),
        }
    }

    /// Reads the latest staged value or falls back to the store.
    #[must_use]
    pub fn get(&self, key: &K) -> Option<&V> {
        self.pending.get(key).or_else(|| self.records.get(key))
    }

    /// Copies an existing value on its first edit. A missing record stays absent.
    pub fn edit(&mut self, key: K) -> Option<&mut V> {
        match self.pending.entry(key) {
            Entry::Occupied(entry) => Some(entry.into_mut()),
            Entry::Vacant(entry) => {
                let value = self.records.get(entry.key())?.clone();
                Some(entry.insert(value))
            }
        }
    }

    /// Stages an existing record or creates its initial value if absent.
    pub fn edit_or_insert_with(&mut self, key: K, initial: impl FnOnce() -> V) -> &mut V {
        self.pending
            .entry(key)
            .or_insert_with_key(|key| self.records.get(key).cloned().unwrap_or_else(initial))
    }

    /// Replaces any pending value without copying the original.
    pub fn put(&mut self, key: K, value: V) {
        self.pending.insert(key, value);
    }

    /// Publishes only the staged records and releases the exclusive borrow.
    pub fn commit(self) {
        self.records.extend(self.pending);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejected_transfer_leaves_both_accounts_unchanged() {
        let mut balances = HashMap::from([("source", 10)]);
        {
            let mut transfer = SparseTransaction::new(&mut balances);
            *transfer.edit("source").unwrap() = 3;
            *transfer.edit_or_insert_with("destination", || 0) = 7;
            assert_eq!(transfer.get(&"source"), Some(&3));
            assert_eq!(transfer.get(&"destination"), Some(&7));
        }
        assert_eq!(balances, HashMap::from([("source", 10)]));
    }

    #[test]
    fn replacement_is_visible_to_later_edits_and_only_the_final_value_is_published() {
        let mut store = HashMap::from([(1, 9)]);
        let mut changes = SparseTransaction::new(&mut store);
        changes.put(1, 4);
        changes.put(2, 8);
        changes.put(1, 7);
        assert_eq!(changes.get(&1), Some(&7));
        *changes.edit(2).unwrap() = 6;
        changes.commit();
        assert_eq!(store, HashMap::from([(1, 7), (2, 6)]));
    }

    #[test]
    fn repeated_edits_copy_one_record_once_and_reads_copy_none() {
        use std::cell::Cell;
        struct Record<'a>(&'a Cell<usize>, u32);
        impl Clone for Record<'_> {
            fn clone(&self) -> Self {
                self.0.set(self.0.get().saturating_add(1));
                Self(self.0, self.1)
            }
        }
        let copies = Cell::new(0);
        let mut records: HashMap<_, _> = (0..1024).map(|id| (id, Record(&copies, id))).collect();
        let mut changes = SparseTransaction::new(&mut records);
        assert_eq!(changes.get(&5).unwrap().1, 5);
        assert_eq!(copies.get(), 0);
        changes.edit(3).unwrap().1 = 40;
        let record = changes.edit_or_insert_with(3, || panic!("already present"));
        assert_eq!(record.1, 40);
        record.1 = 50;
        changes.commit();
        assert_eq!(copies.get(), 1);
        assert_eq!(records.get(&3).unwrap().1, 50);
    }

    #[test]
    fn every_short_edit_sequence_matches_a_full_copy_on_commit_or_rejection() {
        let original = HashMap::from([(0, 10), (1, 20)]);
        for sequence in 0..4096_u32 {
            for accepted in [false, true] {
                let mut store = original.clone();
                let mut reference = original.clone();
                let mut changes = SparseTransaction::new(&mut store);
                for step in 0..4 {
                    let operation = (sequence >> (step * 3)) & 7;
                    let key = operation & 3;
                    if operation < 4 {
                        assert_eq!(changes.edit(key).is_some(), reference.contains_key(&key));
                        if let Some(record) = changes.edit(key) {
                            *record = step;
                            reference.insert(key, step);
                        }
                    } else {
                        *changes.edit_or_insert_with(key, || 42) = step;
                        reference.insert(key, step);
                    }
                    for id in 0..4 {
                        assert_eq!(changes.get(&id), reference.get(&id));
                    }
                }
                if accepted {
                    changes.commit();
                    assert_eq!(store, reference);
                } else {
                    drop(changes);
                    assert_eq!(store, original);
                }
            }
        }
    }
}
