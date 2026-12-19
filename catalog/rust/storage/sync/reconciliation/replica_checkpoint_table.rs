//! Track durable acknowledged positions for a fixed replica roster.
use crate::replica_watermark::replica_watermark;
use std::collections::{BTreeMap, BTreeSet};

/// A rejected replica acknowledgement.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CheckpointError {
    /// Replica is outside the configured roster.
    Unknown,
    /// Revision precedes a previous acknowledgement.
    Regression,
    /// Revision exceeds authoritative head.
    Ahead,
}

/// Tracks acknowledgements and computes the stable retention watermark.
#[derive(Debug)]
pub struct ReplicaCheckpointTable<R> {
    required: BTreeSet<R>,
    acknowledged: BTreeMap<R, u64>,
}
impl<R: Ord + Clone> ReplicaCheckpointTable<R> {
    /// Starts without acknowledgements for the configured roster.
    #[must_use]
    pub fn new(required: BTreeSet<R>) -> Self {
        Self {
            required,
            acknowledged: BTreeMap::new(),
        }
    }
    /// Observes one durable checkpoint.
    /// # Errors
    /// Rejects an unknown replica, regressing checkpoint, or future revision.
    pub fn acknowledge(
        &mut self,
        replica: &R,
        revision: u64,
        head: u64,
    ) -> Result<(), CheckpointError> {
        if !self.required.contains(replica) {
            return Err(CheckpointError::Unknown);
        }
        if revision > head {
            return Err(CheckpointError::Ahead);
        }
        if self
            .acknowledged
            .get(replica)
            .is_some_and(|prior| revision < *prior)
        {
            return Err(CheckpointError::Regression);
        }
        self.acknowledged.insert(replica.clone(), revision);
        Ok(())
    }
    /// Returns the safe-to-prune position if every replica has acknowledged.
    #[must_use]
    pub fn watermark(&self, head: u64) -> Option<u64> {
        replica_watermark(&self.required, &self.acknowledged, head)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn incomplete_roster_blocks_watermark_until_all_acknowledge() {
        let mut table = ReplicaCheckpointTable::new(BTreeSet::from(["a", "b"]));
        assert_eq!(table.acknowledge(&"a", 2, 5), Ok(()));
        assert_eq!(table.watermark(5), None);
        assert_eq!(table.acknowledge(&"b", 4, 5), Ok(()));
        assert_eq!(table.watermark(5), Some(2));
        assert_eq!(table.acknowledge(&"a", 5, 5), Ok(()));
        assert_eq!(table.watermark(5), Some(4));
    }
    #[test]
    fn repeated_checkpoint_at_head_is_idempotent() {
        let mut table = ReplicaCheckpointTable::new(BTreeSet::from(["a"]));
        assert_eq!(table.acknowledge(&"a", u64::MAX, u64::MAX), Ok(()));
        assert_eq!(table.acknowledge(&"a", u64::MAX, u64::MAX), Ok(()));
        assert_eq!(table.watermark(u64::MAX), Some(u64::MAX));
    }
    #[test]
    fn rejected_updates_preserve_durable_checkpoint() {
        let mut table = ReplicaCheckpointTable::new(BTreeSet::from(["a"]));
        assert_eq!(table.acknowledge(&"a", 2, 4), Ok(()));
        assert_eq!(
            table.acknowledge(&"a", 1, 4),
            Err(CheckpointError::Regression)
        );
        assert_eq!(table.acknowledge(&"a", 5, 4), Err(CheckpointError::Ahead));
        assert_eq!(table.acknowledge(&"b", 4, 4), Err(CheckpointError::Unknown));
        assert_eq!(table.watermark(4), Some(2));
    }
}
