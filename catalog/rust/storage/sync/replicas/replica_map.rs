//! Offline map whose keys merge independently using causal registers.

use crate::replica_register::{RegisterEntry, RegisterError, ReplicaRegister};
use std::collections::BTreeMap;

/// An observed-remove-capable map preserving concurrent updates per key.
///
/// Actors must have one continuous logical writer per key. Deleted keys retain
/// causal metadata; transferring only visible values would lose deletion history.
#[derive(Clone, Debug)]
pub struct ReplicaMap<K, A, T> {
    records: BTreeMap<K, ReplicaRegister<A, T>>,
}

impl<K, A, T> Default for ReplicaMap<K, A, T> {
    fn default() -> Self {
        Self {
            records: BTreeMap::new(),
        }
    }
}

impl<K: Ord + Clone, A: Ord + Clone, T: Eq + Clone> ReplicaMap<K, A, T> {
    /// Reads all maximal versions for a key. A missing key has no observed versions.
    #[must_use]
    pub fn versions(&self, key: &K) -> &[RegisterEntry<A, T>] {
        self.records.get(key).map_or(&[], ReplicaRegister::entries)
    }

    /// Updates one key using the actor's observed causal history.
    ///
    /// # Errors
    ///
    /// Returns register counter exhaustion.
    pub fn assign(&mut self, key: &K, actor: &A, value: Option<T>) -> Result<(), RegisterError> {
        if let Some(register) = self.records.get_mut(key) {
            register.assign(actor, value)
        } else {
            let mut register = ReplicaRegister::default();
            register.assign(actor, value)?;
            self.records.insert(key.clone(), register);
            Ok(())
        }
    }

    /// Joins all histories atomically with respect to register merge errors.
    ///
    /// # Errors
    ///
    /// Rejects a conflicting equal-version value without changing this map.
    pub fn merge(&mut self, other: &Self) -> Result<(), RegisterError> {
        let mut merged = self.records.clone();
        for (key, remote) in &other.records {
            merged.entry(key.clone()).or_default().merge(remote)?;
        }
        self.records = merged;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn concurrent_changes_merge_and_new_assignments_resolve_conflicts() {
        let mut local = ReplicaMap::default();
        let mut remote = ReplicaMap::default();
        local
            .assign(&"key", &"a", Some(1))
            .expect("local assignment");
        remote.assign(&"key", &"b", None).expect("remote deletion");
        remote
            .assign(&"other", &"b", Some(9))
            .expect("independent remote assignment");
        local.merge(&remote).expect("merge remote records");
        assert_eq!(local.versions(&"key").len(), 2);
        assert_eq!(local.versions(&"other")[0].value(), Some(&9));
        assert_eq!(local.versions(&"unknown"), []);
        local
            .assign(&"key", &"a", None)
            .expect("resolve conflict by deleting");
        remote.merge(&local).expect("merge resolved local records");
        assert_eq!(remote.versions(&"key").len(), 1);
        assert_eq!(remote.versions(&"key")[0].value(), None);
        let mut invalid = ReplicaMap::default();
        invalid
            .assign(&"new", &"b", Some(8))
            .expect("unrelated assignment");
        invalid
            .assign(&"other", &"b", Some(10))
            .expect("divergent assignment");
        assert_eq!(local.merge(&invalid), Err(RegisterError::DivergentVersion));
        assert_eq!(local.versions(&"new"), []);
    }
}
