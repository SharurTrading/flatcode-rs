//! Bound in-flight jobs globally and per group.
use std::collections::BTreeMap;
use std::num::NonZeroUsize;

/// Why a job cannot be admitted.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AdmissionError {
    /// An active job already uses this identity.
    Duplicate,
    /// Global active limit is reached.
    Total,
    /// Group limit is reached.
    Group,
}

/// Active identities with fixed total and per-group concurrency limits.
#[derive(Debug)]
pub struct GroupAdmission<K, G> {
    total: NonZeroUsize,
    per_group: NonZeroUsize,
    active: BTreeMap<K, G>,
}
impl<K: Ord, G: Eq> GroupAdmission<K, G> {
    /// Creates an idle admission tracker.
    #[must_use]
    pub fn new(total: NonZeroUsize, per_group: NonZeroUsize) -> Self {
        Self {
            total,
            per_group,
            active: BTreeMap::new(),
        }
    }
    /// Starts a job if both limits allow it.
    /// # Errors
    /// Returns both inputs and the rejection reason without admitting work.
    pub fn begin(&mut self, key: K, group: G) -> Result<(), (K, G, AdmissionError)> {
        if self.active.contains_key(&key) {
            return Err((key, group, AdmissionError::Duplicate));
        }
        if self.active.len() == self.total.get() {
            return Err((key, group, AdmissionError::Total));
        }
        if self
            .active
            .values()
            .filter(|existing| **existing == group)
            .count()
            >= self.per_group.get()
        {
            return Err((key, group, AdmissionError::Group));
        }
        self.active.insert(key, group);
        Ok(())
    }
    /// Reports whether any active jobs remain.
    #[must_use]
    pub fn is_idle(&self) -> bool {
        self.active.is_empty()
    }
    /// Removes a known active job and returns its group.
    pub fn complete(&mut self, key: &K) -> Option<G> {
        self.active.remove(key)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn group_cap_leaves_other_group_eligible() {
        let mut admission =
            GroupAdmission::new(NonZeroUsize::new(2).expect("positive"), NonZeroUsize::MIN);
        assert_eq!(admission.begin(1, "a"), Ok(()));
        assert_eq!(
            admission.begin(2, "a"),
            Err((2, "a", AdmissionError::Group))
        );
        assert_eq!(admission.begin(2, "b"), Ok(()));
        assert_eq!(
            admission.begin(3, "c"),
            Err((3, "c", AdmissionError::Total))
        );
    }
    #[test]
    fn completion_releases_capacity_once() {
        let mut admission = GroupAdmission::new(NonZeroUsize::MIN, NonZeroUsize::MIN);
        assert_eq!(admission.begin(1, "a"), Ok(()));
        assert_eq!(admission.complete(&1), Some("a"));
        assert_eq!(admission.complete(&1), None);
        assert_eq!(admission.begin(2, "a"), Ok(()));
    }
    #[test]
    fn duplicate_identity_cannot_change_its_active_group() {
        let mut admission =
            GroupAdmission::new(NonZeroUsize::new(2).expect("positive"), NonZeroUsize::MIN);
        assert_eq!(admission.begin(1, "a"), Ok(()));
        assert_eq!(
            admission.begin(1, "b"),
            Err((1, "b", AdmissionError::Duplicate))
        );
        assert_eq!(admission.complete(&1), Some("a"));
    }
}
