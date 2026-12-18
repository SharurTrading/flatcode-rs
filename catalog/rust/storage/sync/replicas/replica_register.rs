//! Multi-value causal register, preserving concurrent writes and deletes.

use crate::version_vector::{CausalOrder, VersionVector};

/// A register update failure.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RegisterError {
    /// The local actor cannot advance its counter.
    CounterExhausted,
    /// A causal version carried two distinct values.
    DivergentVersion,
}

/// A versioned value, where absence represents a deletion.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RegisterEntry<A, T> {
    version: VersionVector<A>,
    value: Option<T>,
}

impl<A, T> RegisterEntry<A, T> {
    /// Returns the entry's causal version.
    #[must_use]
    pub const fn version(&self) -> &VersionVector<A> {
        &self.version
    }

    /// Returns the value, or `None` for a tombstone.
    #[must_use]
    pub const fn value(&self) -> Option<&T> {
        self.value.as_ref()
    }
}

/// A register retaining all causally maximal writes, including tombstones.
///
/// Actor identities must identify a single logical writer with a continuous
/// history for this register. Keep tombstones until causally safe to discard.
#[derive(Clone, Debug)]
pub struct ReplicaRegister<A, T> {
    entries: Vec<RegisterEntry<A, T>>,
}

impl<A, T> Default for ReplicaRegister<A, T> {
    fn default() -> Self {
        Self {
            entries: Vec::new(),
        }
    }
}

impl<A: Ord + Clone, T: Eq + Clone> ReplicaRegister<A, T> {
    /// Returns maximal observed versions. Entry order is unspecified.
    #[must_use]
    pub fn entries(&self) -> &[RegisterEntry<A, T>] {
        &self.entries
    }

    /// Writes or deletes after observing every currently retained version.
    ///
    /// # Errors
    ///
    /// Returns counter exhaustion without modifying the register.
    pub fn assign(&mut self, actor: &A, value: Option<T>) -> Result<(), RegisterError> {
        let mut version = VersionVector::default();
        for entry in &self.entries {
            version.join(&entry.version);
        }
        version
            .advance(actor)
            .ok_or(RegisterError::CounterExhausted)?;
        self.entries = vec![RegisterEntry { version, value }];
        Ok(())
    }

    /// Joins two histories, retaining concurrent values and discarding dominated ones.
    ///
    /// # Errors
    ///
    /// Rejects matching causal versions with different contents.
    pub fn merge(&mut self, other: &Self) -> Result<(), RegisterError> {
        for left in &self.entries {
            for right in &other.entries {
                if left.version.compare(&right.version) == CausalOrder::Equal
                    && left.value != right.value
                {
                    return Err(RegisterError::DivergentVersion);
                }
            }
        }
        let candidates = self.entries.iter().chain(&other.entries);
        let mut merged = Vec::new();
        for candidate in candidates.clone() {
            if candidates
                .clone()
                .any(|entry| candidate.version.compare(&entry.version) == CausalOrder::Before)
            {
                continue;
            }
            if !merged.contains(candidate) {
                merged.push(candidate.clone());
            }
        }
        self.entries = merged;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn contract() {
        let mut a = ReplicaRegister::default();
        let mut b = ReplicaRegister::default();
        a.assign(&"a", Some(1)).unwrap();
        b.assign(&"b", None).unwrap();
        a.merge(&b).unwrap();
        b.merge(&a).unwrap();
        assert_eq!(a.entries().len(), 2);
        assert_eq!(b.entries().len(), 2);
        assert!(a.entries().iter().any(|entry| entry.value().is_none()));
        a.assign(&"a", Some(2)).unwrap();
        b.merge(&a).unwrap();
        assert_eq!(b.entries()[0].value(), Some(&2));
        a.merge(&b).unwrap();
        assert_eq!(a.entries().len(), 1);
        let mut invalid = ReplicaRegister::default();
        invalid.assign(&"b", Some(3)).unwrap();
        let mut original = ReplicaRegister::default();
        original.assign(&"b", Some(4)).unwrap();
        assert_eq!(
            original.merge(&invalid),
            Err(RegisterError::DivergentVersion)
        );
        assert_eq!(original.entries()[0].value(), Some(&4));
    }
}
