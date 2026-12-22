//! Per-partition concurrency bulkheads keyed by caller-chosen partitions.

use std::collections::HashMap;
use std::fmt;
use std::hash::Hash;
use std::sync::Arc;

/// A partition could not be registered; the key is returned to the caller.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BulkheadError<K> {
    /// The partition limit must be positive.
    ZeroLimit {
        /// Partition key that was rejected.
        partition: K,
    },
    /// The partition is already registered.
    DuplicatePartition {
        /// Partition key that was rejected.
        partition: K,
    },
}

impl<K> BulkheadError<K> {
    /// Recovers the rejected partition key.
    pub fn into_partition(self) -> K {
        match self {
            Self::ZeroLimit { partition } | Self::DuplicatePartition { partition } => partition,
        }
    }
}

impl<K> fmt::Display for BulkheadError<K> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ZeroLimit { .. } => formatter.write_str("bulkhead limit must be positive"),
            Self::DuplicatePartition { .. } => {
                formatter.write_str("bulkhead partition is already registered")
            }
        }
    }
}

impl<K: fmt::Debug> std::error::Error for BulkheadError<K> {}

/// Entry into a partition was denied.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EnterError {
    /// The partition was never registered.
    UnknownPartition,
    /// The partition already holds its limit of active permits.
    Full {
        /// Active permit limit for the partition.
        limit: usize,
    },
}

impl fmt::Display for EnterError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::UnknownPartition => formatter.write_str("unknown bulkhead partition"),
            Self::Full { .. } => formatter.write_str("bulkhead partition is full"),
        }
    }
}

impl std::error::Error for EnterError {}

/// Owned token proving one active slot in a partition.
///
/// A permit can be released once, by the registry that issued it.
/// Dropping it without release leaks the slot.
#[must_use = "pass the permit to Bulkheads::exit to release its slot"]
#[derive(Debug)]
pub struct BulkheadPermit<K> {
    partition: K,
    issuer: Arc<()>,
}

impl<K> BulkheadPermit<K> {
    /// Returns the partition this permit holds a slot in.
    #[must_use]
    pub const fn partition(&self) -> &K {
        &self.partition
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct PartitionState {
    limit: usize,
    active: usize,
}

/// Independent concurrency limits, one per registered partition.
#[derive(Debug)]
pub struct Bulkheads<K: Eq + Hash + Clone> {
    partitions: HashMap<K, PartitionState>,
    issuer: Arc<()>,
}

impl<K: Eq + Hash + Clone> Bulkheads<K> {
    /// Creates an empty registry with no partitions.
    #[must_use]
    pub fn new() -> Self {
        Self {
            partitions: HashMap::new(),
            issuer: Arc::new(()),
        }
    }

    /// Registers a partition with a positive active-permit limit.
    ///
    /// # Errors
    /// Returns the key inside the error if the limit is zero or the
    /// partition is already registered, without changing state.
    pub fn register(&mut self, partition: K, limit: usize) -> Result<(), BulkheadError<K>> {
        if limit == 0 {
            return Err(BulkheadError::ZeroLimit { partition });
        }
        if self.partitions.contains_key(&partition) {
            return Err(BulkheadError::DuplicatePartition { partition });
        }
        self.partitions
            .insert(partition, PartitionState { limit, active: 0 });
        Ok(())
    }

    /// Takes one slot in a partition, returning its permit.
    ///
    /// # Errors
    /// Returns an error without changing state if the partition is
    /// unknown or already at its limit.
    pub fn try_enter(&mut self, partition: &K) -> Result<BulkheadPermit<K>, EnterError> {
        let state = self
            .partitions
            .get_mut(partition)
            .ok_or(EnterError::UnknownPartition)?;
        if state.active >= state.limit {
            return Err(EnterError::Full { limit: state.limit });
        }
        state.active = state.active.saturating_add(1);
        Ok(BulkheadPermit {
            partition: partition.clone(),
            issuer: Arc::clone(&self.issuer),
        })
    }

    /// Releases the slot held by a permit.
    ///
    /// # Errors
    /// Returns the original permit without changing state when it was
    /// issued by another registry or has no active slot.
    pub fn exit(&mut self, permit: BulkheadPermit<K>) -> Result<(), BulkheadPermit<K>> {
        if !Arc::ptr_eq(&self.issuer, &permit.issuer) {
            return Err(permit);
        }
        let Some(state) = self.partitions.get_mut(&permit.partition) else {
            return Err(permit);
        };
        if state.active == 0 {
            return Err(permit);
        }
        state.active = state.active.saturating_sub(1);
        Ok(())
    }

    /// Returns active permits in a partition, or `None` if unregistered.
    #[must_use]
    pub fn active(&self, partition: &K) -> Option<usize> {
        self.partitions.get(partition).map(|state| state.active)
    }

    /// Returns the limit of a partition, or `None` if unregistered.
    #[must_use]
    pub fn limit(&self, partition: &K) -> Option<usize> {
        self.partitions.get(partition).map(|state| state.limit)
    }
}

impl<K: Eq + Hash + Clone> Default for Bulkheads<K> {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_zero_limit_and_returns_key() {
        let mut bulkheads = Bulkheads::new();
        let error = bulkheads
            .register(String::from("db"), 0)
            .expect_err("zero limit is invalid");
        assert_eq!(error.into_partition(), "db");
        assert_eq!(bulkheads.limit(&String::from("db")), None);
    }

    #[test]
    fn rejects_duplicate_partition_and_keeps_original_limit() {
        let mut bulkheads = Bulkheads::new();
        bulkheads.register("db", 2).expect("first registration");
        let error = bulkheads
            .register("db", 5)
            .expect_err("duplicate partition");
        assert_eq!(error.into_partition(), "db");
        assert_eq!(bulkheads.limit(&"db"), Some(2));
    }

    #[test]
    fn unknown_partition_cannot_be_entered() {
        let mut bulkheads: Bulkheads<&str> = Bulkheads::new();
        assert!(matches!(
            bulkheads.try_enter(&"missing"),
            Err(EnterError::UnknownPartition)
        ));
        assert_eq!(bulkheads.active(&"missing"), None);
    }

    #[test]
    fn full_partition_denies_entry_without_changing_active() {
        let mut bulkheads = Bulkheads::new();
        bulkheads.register("db", 1).expect("registration");
        let permit = bulkheads.try_enter(&"db").expect("slot available");
        assert!(matches!(
            bulkheads.try_enter(&"db"),
            Err(EnterError::Full { limit: 1 })
        ));
        assert_eq!(bulkheads.active(&"db"), Some(1));
        assert!(bulkheads.exit(permit).is_ok());
        assert_eq!(bulkheads.active(&"db"), Some(0));
    }

    #[test]
    fn partitions_have_independent_limits() {
        let mut bulkheads = Bulkheads::new();
        bulkheads.register("db", 1).expect("registration");
        bulkheads.register("http", 1).expect("registration");
        let db_permit = bulkheads.try_enter(&"db").expect("slot available");
        let http_permit = bulkheads.try_enter(&"http").expect("slot available");
        assert_eq!(db_permit.partition(), &"db");
        assert!(bulkheads.exit(db_permit).is_ok());
        assert_eq!(bulkheads.active(&"http"), Some(1));
        assert!(bulkheads.exit(http_permit).is_ok());
    }

    #[test]
    fn exit_reopens_a_slot() {
        let mut bulkheads = Bulkheads::new();
        bulkheads.register("db", 1).expect("registration");
        let permit = bulkheads.try_enter(&"db").expect("slot available");
        assert!(bulkheads.exit(permit).is_ok());
        let again = bulkheads.try_enter(&"db").expect("slot reopened");
        assert!(bulkheads.exit(again).is_ok());
        assert_eq!(bulkheads.active(&"db"), Some(0));
    }

    #[test]
    fn foreign_permit_cannot_release_an_occupied_partition() {
        let mut owner = Bulkheads::new();
        let mut other = Bulkheads::new();
        owner.register("db", 1).expect("registration");
        other.register("db", 1).expect("registration");
        let owner_permit = owner.try_enter(&"db").expect("owner slot available");
        let other_permit = other.try_enter(&"db").expect("other slot available");

        let owner_permit = other
            .exit(owner_permit)
            .expect_err("foreign permit rejected");
        assert_eq!(other.active(&"db"), Some(1));
        assert!(matches!(
            other.try_enter(&"db"),
            Err(EnterError::Full { limit: 1 })
        ));
        assert_eq!(owner.active(&"db"), Some(1));

        assert!(owner.exit(owner_permit).is_ok());
        assert_eq!(owner.active(&"db"), Some(0));
        assert!(other.exit(other_permit).is_ok());
        assert_eq!(other.active(&"db"), Some(0));
    }
}
