//! Causal comparison and advancement of per-replica versions.

use std::collections::BTreeMap;

/// Causal ordering of two vectors.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CausalOrder {
    /// Identical observations.
    Equal,
    /// Every event here is observed by the other vector.
    Before,
    /// Every event in the other vector is observed here.
    After,
    /// Each vector has events absent from the other.
    Concurrent,
}

/// Version counters indexed by stable actor identity. Missing counters are zero.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct VersionVector<A> {
    counters: BTreeMap<A, u64>,
}

impl<A> Default for VersionVector<A> {
    fn default() -> Self {
        Self {
            counters: BTreeMap::new(),
        }
    }
}

impl<A: Ord + Clone> VersionVector<A> {
    /// Returns the observed counter of an actor.
    #[must_use]
    pub fn counter(&self, actor: &A) -> u64 {
        self.counters.get(actor).copied().unwrap_or(0)
    }

    /// Observes the given counter without moving backwards.
    pub fn observe(&mut self, actor: &A, counter: u64) {
        if counter > self.counter(actor) {
            self.counters.insert(actor.clone(), counter);
        }
    }

    /// Advances one actor, returning its new counter or `None` at exhaustion.
    pub fn advance(&mut self, actor: &A) -> Option<u64> {
        let next = self.counter(actor).checked_add(1)?;
        self.observe(actor, next);
        Some(next)
    }

    /// Joins the observations from both vectors.
    pub fn join(&mut self, other: &Self) {
        for (actor, counter) in &other.counters {
            self.observe(actor, *counter);
        }
    }

    /// Compares causal histories using zero for absent actors.
    #[must_use]
    pub fn compare(&self, other: &Self) -> CausalOrder {
        let greater = self
            .counters
            .iter()
            .any(|(actor, value)| *value > other.counter(actor));
        let less = other
            .counters
            .iter()
            .any(|(actor, value)| *value > self.counter(actor));
        match (greater, less) {
            (false, false) => CausalOrder::Equal,
            (false, true) => CausalOrder::Before,
            (true, false) => CausalOrder::After,
            (true, true) => CausalOrder::Concurrent,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn contract() {
        let mut a = VersionVector::default();
        let mut b = VersionVector::default();
        a.observe(&"a", 0);
        assert_eq!(a, b);
        assert_eq!(a.advance(&"a"), Some(1));
        assert_eq!(a.compare(&b), CausalOrder::After);
        assert_eq!(b.compare(&a), CausalOrder::Before);
        b.advance(&"b");
        assert_eq!(a.compare(&b), CausalOrder::Concurrent);
        a.join(&b);
        b.join(&a);
        assert_eq!(a.compare(&b), CausalOrder::Equal);
        a.observe(&"a", u64::MAX);
        a.observe(&"a", 1);
        assert_eq!(a.advance(&"a"), None);
        assert_eq!(a.counter(&"a"), u64::MAX);
    }
}
