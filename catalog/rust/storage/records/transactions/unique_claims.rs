//! Exclusive secondary identifiers that can be replaced atomically.
use std::collections::{BTreeMap, BTreeSet};

/// A mapping from unique claim keys to their record owners.
#[derive(Debug)]
pub struct UniqueClaims<K, O> {
    claims: BTreeMap<K, O>,
}
impl<K: Ord, O: Eq + Clone> Default for UniqueClaims<K, O> {
    fn default() -> Self {
        Self::new()
    }
}
impl<K: Ord, O: Eq + Clone> UniqueClaims<K, O> {
    /// Creates an empty claim index.
    #[must_use]
    pub fn new() -> Self {
        Self {
            claims: BTreeMap::new(),
        }
    }

    /// Replaces one owner's entire claim set. An empty set releases all claims.
    /// # Errors
    /// Returns the complete supplied set when another owner has a conflicting key.
    pub fn replace(&mut self, owner: &O, keys: BTreeSet<K>) -> Result<(), BTreeSet<K>> {
        if keys.iter().any(|key| {
            self.claims
                .get(key)
                .is_some_and(|existing| existing != owner)
        }) {
            return Err(keys);
        }
        self.claims.retain(|_, existing| existing != owner);
        self.claims
            .extend(keys.into_iter().map(|key| (key, owner.clone())));
        Ok(())
    }

    /// Returns the record owning a secondary identifier, if any.
    #[must_use]
    pub fn owner(&self, key: &K) -> Option<&O> {
        self.claims.get(key)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn replacement_releases_old_claims_and_keeps_shared_owner_claim() {
        let mut claims = UniqueClaims::new();
        assert_eq!(claims.replace(&1, BTreeSet::from(["a", "b"])), Ok(()));
        assert_eq!(claims.replace(&1, BTreeSet::from(["b", "c"])), Ok(()));
        assert_eq!(claims.owner(&"a"), None);
        assert_eq!(claims.owner(&"b"), Some(&1));
        assert_eq!(claims.owner(&"c"), Some(&1));
    }
    #[test]
    fn collision_rejects_entire_replacement() {
        let mut claims = UniqueClaims::new();
        assert_eq!(claims.replace(&1, BTreeSet::from(["a"])), Ok(()));
        assert_eq!(claims.replace(&2, BTreeSet::from(["b"])), Ok(()));
        assert_eq!(
            claims.replace(&1, BTreeSet::from(["b", "c"])),
            Err(BTreeSet::from(["b", "c"]))
        );
        assert_eq!(claims.owner(&"a"), Some(&1));
        assert_eq!(claims.owner(&"c"), None);
    }
    #[test]
    fn empty_replacement_releases_claim_for_other_owner() {
        let mut claims = UniqueClaims::new();
        assert_eq!(claims.replace(&1, BTreeSet::from(["a"])), Ok(()));
        assert_eq!(claims.replace(&1, BTreeSet::new()), Ok(()));
        assert_eq!(claims.replace(&2, BTreeSet::from(["a"])), Ok(()));
        assert_eq!(claims.owner(&"a"), Some(&2));
    }
}
