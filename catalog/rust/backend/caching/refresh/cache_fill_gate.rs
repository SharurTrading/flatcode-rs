//! Track refresh work without allowing obsolete writes.
use std::collections::BTreeMap;
use std::num::NonZeroU64;

/// Rejection of a new fill, retaining the key.
#[derive(Debug, PartialEq, Eq)]
pub enum FillError<K> {
    /// A fill for this key is already current.
    InFlight(K),
    /// Generation identities are exhausted.
    Exhausted(K),
}

/// An in-memory fill coordinator; generations are local to this instance.
#[derive(Debug)]
pub struct CacheFillGate<K> {
    generations: BTreeMap<K, NonZeroU64>,
    last: u64,
}

impl<K: Ord> Default for CacheFillGate<K> {
    fn default() -> Self {
        Self::new()
    }
}

impl<K: Ord> CacheFillGate<K> {
    /// Creates an idle gate.
    #[must_use]
    pub fn new() -> Self {
        Self {
            generations: BTreeMap::new(),
            last: 0,
        }
    }

    /// Issues a new fill generation.
    /// # Errors
    /// Rejects duplicate work or exhausted generations, retaining the supplied key.
    pub fn begin(&mut self, key: K) -> Result<NonZeroU64, FillError<K>> {
        if self.generations.contains_key(&key) {
            return Err(FillError::InFlight(key));
        }
        let Some(generation) = self.last.checked_add(1).and_then(NonZeroU64::new) else {
            return Err(FillError::Exhausted(key));
        };
        self.last = generation.get();
        self.generations.insert(key, generation);
        Ok(generation)
    }

    /// Accepts completion once for the current generation.
    pub fn finish(&mut self, key: &K, generation: NonZeroU64) -> bool {
        if self.generations.get(key) != Some(&generation) {
            return false;
        }
        self.generations.remove(key);
        true
    }

    /// Obsoletes any fill for the key, allowing a replacement.
    pub fn invalidate(&mut self, key: &K) {
        self.generations.remove(key);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn duplicate_begin_preserves_current_fill() {
        let mut gate = CacheFillGate::new();
        let generation = gate.begin("a").expect("new fill");
        assert_eq!(gate.begin("a"), Err(FillError::InFlight("a")));
        assert!(gate.finish(&"a", generation));
        assert!(!gate.finish(&"a", generation));
    }
    #[test]
    fn invalidation_rejects_late_completion_without_removing_new_fill() {
        let mut gate = CacheFillGate::new();
        let old = gate.begin("a").expect("new fill");
        gate.invalidate(&"a");
        let new = gate.begin("a").expect("replacement fill");
        assert!(!gate.finish(&"a", old));
        assert!(gate.finish(&"a", new));
    }
    #[test]
    fn exhausted_generation_never_wraps_to_old_identity() {
        let mut gate = CacheFillGate {
            generations: BTreeMap::new(),
            last: u64::MAX,
        };
        assert_eq!(gate.begin("a"), Err(FillError::Exhausted("a")));
    }
}
