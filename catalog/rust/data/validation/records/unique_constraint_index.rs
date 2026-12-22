//! Mutable unique secondary-key index with atomic rollback and colliding ID reporting.
//!
//! ```rust
//! use app_components::unique_constraint_index::UniqueConstraintIndex;
//!
//! let mut index = UniqueConstraintIndex::default();
//! assert_eq!(index.try_insert(1_u64, "alice@example.com"), Ok(()));
//! assert_eq!(
//!     index.try_insert(2, "alice@example.com"),
//!     Err(
//!         app_components::unique_constraint_index::UniqueViolation::DuplicateSecondaryKey {
//!             id: 2,
//!             secondary_key: "alice@example.com",
//!             existing_id: 1,
//!         }
//!     )
//! );
//! assert_eq!(index.id_of(&"alice@example.com"), Some(&1));
//! ```

use std::{collections::BTreeMap, error::Error, fmt};

/// Failure returned when an insert or replace would break primary or secondary
/// uniqueness. The index remains completely unchanged and all rejected values
/// are returned intact alongside the colliding existing identifier or key.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UniqueViolation<Id, K> {
    /// Primary `id` is already present in the index.
    DuplicateId {
        /// Unapplied primary identifier.
        id: Id,
        /// Unapplied secondary key.
        secondary_key: K,
        /// Secondary key currently bound to `id`.
        existing_key: K,
    },
    /// Secondary key is already owned by a different primary `existing_id`.
    DuplicateSecondaryKey {
        /// Unapplied primary identifier.
        id: Id,
        /// Conflicting secondary key.
        secondary_key: K,
        /// Primary identifier currently holding `secondary_key`.
        existing_id: Id,
    },
}

impl<Id: fmt::Display, K: fmt::Display> fmt::Display for UniqueViolation<Id, K> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DuplicateId { id, .. } => write!(f, "primary id '{id}' already exists"),
            Self::DuplicateSecondaryKey {
                secondary_key,
                existing_id,
                ..
            } => write!(
                f,
                "secondary key '{secondary_key}' already assigned to id '{existing_id}'"
            ),
        }
    }
}

impl<Id: fmt::Display + fmt::Debug, K: fmt::Display + fmt::Debug> Error for UniqueViolation<Id, K> {}

/// Maintains a strict bijection between primary IDs and unique secondary keys.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UniqueConstraintIndex<Id, K> {
    id_to_key: BTreeMap<Id, K>,
    key_to_id: BTreeMap<K, Id>,
}

impl<Id, K> Default for UniqueConstraintIndex<Id, K> {
    fn default() -> Self {
        Self {
            id_to_key: BTreeMap::new(),
            key_to_id: BTreeMap::new(),
        }
    }
}

impl<Id: Ord + Clone, K: Ord + Clone> UniqueConstraintIndex<Id, K> {
    /// Inserts a new `(id, secondary_key)` pair only if neither is already used.
    ///
    /// # Errors
    /// Returns [`UniqueViolation`] with the rejected values and exact colliding
    /// entry intact, leaving the index unchanged.
    pub fn try_insert(&mut self, id: Id, secondary_key: K) -> Result<(), UniqueViolation<Id, K>> {
        if let Some(existing_key) = self.id_to_key.get(&id) {
            return Err(UniqueViolation::DuplicateId {
                id,
                secondary_key,
                existing_key: existing_key.clone(),
            });
        }
        if let Some(existing_id) = self.key_to_id.get(&secondary_key) {
            return Err(UniqueViolation::DuplicateSecondaryKey {
                id,
                secondary_key,
                existing_id: existing_id.clone(),
            });
        }
        self.key_to_id.insert(secondary_key.clone(), id.clone());
        self.id_to_key.insert(id, secondary_key);
        Ok(())
    }

    /// Inserts `id` or updates its secondary key atomically.
    ///
    /// Returns `Ok(Some(old_key))` when replacing an existing entry, or
    /// `Ok(None)` when inserting a new `id`. Reassigning an `id` to its own
    /// current key succeeds as a no-op returning `Ok(Some(old_key))`.
    ///
    /// # Errors
    /// Returns [`UniqueViolation::DuplicateSecondaryKey`] if `new_key` is
    /// already bound to a different primary ID, leaving the prior binding for
    /// `id` intact.
    pub fn replace(&mut self, id: Id, new_key: K) -> Result<Option<K>, UniqueViolation<Id, K>> {
        if let Some(existing_id) = self.key_to_id.get(&new_key)
            && existing_id != &id
        {
            return Err(UniqueViolation::DuplicateSecondaryKey {
                id,
                secondary_key: new_key,
                existing_id: existing_id.clone(),
            });
        }
        if let Some(old_key) = self.id_to_key.get(&id).cloned() {
            if old_key == new_key {
                return Ok(Some(old_key));
            }
            self.key_to_id.remove(&old_key);
            self.key_to_id.insert(new_key.clone(), id.clone());
            self.id_to_key.insert(id, new_key);
            Ok(Some(old_key))
        } else {
            self.key_to_id.insert(new_key.clone(), id.clone());
            self.id_to_key.insert(id, new_key);
            Ok(None)
        }
    }

    /// Removes `id` and frees its secondary key for reuse.
    pub fn remove(&mut self, id: &Id) -> Option<K> {
        let old_key = self.id_to_key.remove(id)?;
        self.key_to_id.remove(&old_key);
        Some(old_key)
    }

    /// Returns the secondary key bound to `id`, if present.
    #[must_use]
    pub fn key_of(&self, id: &Id) -> Option<&K> {
        self.id_to_key.get(id)
    }

    /// Returns the primary ID holding `secondary_key`, if present.
    #[must_use]
    pub fn id_of(&self, secondary_key: &K) -> Option<&Id> {
        self.key_to_id.get(secondary_key)
    }

    /// Returns the number of live entries.
    #[must_use]
    pub fn len(&self) -> usize {
        self.id_to_key.len()
    }

    /// Returns whether the index contains no entries.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.id_to_key.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_duplicate_id_and_secondary_key_atomically_with_colliding_owner() {
        let mut idx = UniqueConstraintIndex::default();
        assert_eq!(idx.try_insert(1_u64, "a@x"), Ok(()));
        let dup_id = idx.try_insert(1, "b@x").unwrap_err();
        assert_eq!(
            dup_id,
            UniqueViolation::DuplicateId {
                id: 1,
                secondary_key: "b@x",
                existing_key: "a@x",
            }
        );
        assert_eq!(dup_id.to_string(), "primary id '1' already exists");
        assert_eq!(idx.id_of(&"b@x"), None);

        let dup_key = idx.try_insert(2, "a@x").unwrap_err();
        assert_eq!(
            dup_key,
            UniqueViolation::DuplicateSecondaryKey {
                id: 2,
                secondary_key: "a@x",
                existing_id: 1,
            }
        );
        assert_eq!(
            dup_key.to_string(),
            "secondary key 'a@x' already assigned to id '1'"
        );
        assert_eq!(idx.len(), 1);
        assert_eq!(idx.key_of(&2), None);
    }

    #[test]
    fn rolls_back_failed_replace_and_frees_keys_after_successful_replace_or_remove() {
        let mut idx = UniqueConstraintIndex::default();
        assert_eq!(idx.replace(1_u64, "k1"), Ok(None));
        assert_eq!(idx.replace(2, "k2"), Ok(None));
        assert_eq!(idx.replace(1, "k1"), Ok(Some("k1")));
        assert_eq!(
            idx.replace(1, "k2"),
            Err(UniqueViolation::DuplicateSecondaryKey {
                id: 1,
                secondary_key: "k2",
                existing_id: 2,
            })
        );
        assert_eq!(idx.key_of(&1), Some(&"k1"));
        assert_eq!(idx.id_of(&"k1"), Some(&1));
        assert_eq!(idx.id_of(&"k2"), Some(&2));

        assert_eq!(idx.replace(1, "k3"), Ok(Some("k1")));
        assert_eq!(idx.id_of(&"k1"), None);
        assert_eq!(idx.try_insert(3, "k1"), Ok(()));
        assert_eq!(idx.remove(&2), Some("k2"));
        assert_eq!(idx.id_of(&"k2"), None);
        assert_eq!(idx.remove(&999), None);
        assert_eq!(idx.len(), 2);
        assert!(!idx.is_empty());
    }
}
