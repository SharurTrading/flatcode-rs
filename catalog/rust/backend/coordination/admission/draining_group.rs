//! Compose group admission with one-way shutdown and draining.
use crate::group_admission::{AdmissionError, GroupAdmission};
use std::num::NonZeroUsize;

/// Why a new job was not admitted.
#[derive(Debug, PartialEq, Eq)]
pub enum DrainError<K, G> {
    /// The group has closed admission.
    Closed(K, G),
    /// Admission limit or identity restriction.
    Rejected(K, G, AdmissionError),
}

/// A group admission owner with an explicit one-way close operation.
#[derive(Debug)]
pub struct DrainingGroup<K, G> {
    group: GroupAdmission<K, G>,
    closed: bool,
}
impl<K: Ord, G: Eq> DrainingGroup<K, G> {
    /// Creates an open group.
    #[must_use]
    pub fn new(total: NonZeroUsize, per_group: NonZeroUsize) -> Self {
        Self {
            group: GroupAdmission::new(total, per_group),
            closed: false,
        }
    }
    /// Admits work while open and capacity allows.
    /// # Errors
    /// Returns rejected inputs if closed, duplicate, or capacity constrained.
    pub fn begin(&mut self, key: K, group: G) -> Result<(), DrainError<K, G>> {
        if self.closed {
            return Err(DrainError::Closed(key, group));
        }
        self.group
            .begin(key, group)
            .map_err(|(key, group, reason)| DrainError::Rejected(key, group, reason))
    }
    /// Closes admission permanently.
    pub fn close(&mut self) {
        self.closed = true;
    }
    /// Completes a known job once and returns its group.
    pub fn complete(&mut self, key: &K) -> Option<G> {
        self.group.complete(key)
    }
    /// Reports that admission is closed and all active jobs are complete.
    #[must_use]
    pub fn drained(&self) -> bool {
        self.closed && self.group.is_idle()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn close_preserves_existing_work_and_refuses_new_jobs() {
        let mut group = DrainingGroup::new(NonZeroUsize::MIN, NonZeroUsize::MIN);
        assert_eq!(group.begin(1, "a"), Ok(()));
        group.close();
        assert!(!group.drained());
        assert_eq!(group.begin(2, "b"), Err(DrainError::Closed(2, "b")));
        assert_eq!(group.complete(&1), Some("a"));
        assert!(group.drained());
    }
    #[test]
    fn empty_group_drains_only_after_close() {
        let mut group = DrainingGroup::<u8, u8>::new(NonZeroUsize::MIN, NonZeroUsize::MIN);
        assert!(!group.drained());
        group.close();
        group.close();
        assert!(group.drained());
    }
    #[test]
    fn rejected_admission_and_unknown_completion_do_not_change_drain_count() {
        let mut group = DrainingGroup::new(NonZeroUsize::MIN, NonZeroUsize::MIN);
        assert_eq!(group.begin(1, "a"), Ok(()));
        assert_eq!(
            group.begin(2, "a"),
            Err(DrainError::Rejected(2, "a", AdmissionError::Total))
        );
        assert_eq!(group.complete(&2), None);
        group.close();
        assert!(!group.drained());
        assert_eq!(group.complete(&1), Some("a"));
        assert_eq!(group.complete(&1), None);
        assert!(group.drained());
    }
}
