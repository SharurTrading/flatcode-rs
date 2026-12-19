//! Validate a staged write set against a transaction's observed revisions.
use crate::read_set_validation::read_set_validation;
use std::collections::BTreeMap;

/// Why an optimistic write plan cannot proceed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WritePlanError {
    /// A staged write lacks a corresponding expected revision.
    UnobservedWrite,
    /// At least one read observation is no longer current.
    Conflict,
}

/// Final desired values by key, where `None` denotes deletion.
pub type StagedWrites<K, V> = BTreeMap<K, Option<V>>;

/// Validates all read observations and requires each modified key to be
/// observed, including expected absence for new keys. Caller must apply the
/// returned changes before allowing other writes.
/// # Errors
/// Returns the original writes on unobserved writes or conflicting reads.
pub fn conditional_write_plan<K: Ord, V>(
    current: &BTreeMap<K, u64>,
    reads: &BTreeMap<K, Option<u64>>,
    writes: StagedWrites<K, V>,
) -> Result<StagedWrites<K, V>, (WritePlanError, StagedWrites<K, V>)> {
    if writes.keys().any(|key| !reads.contains_key(key)) {
        return Err((WritePlanError::UnobservedWrite, writes));
    }
    if read_set_validation(current, reads).is_some() {
        return Err((WritePlanError::Conflict, writes));
    }
    Ok(writes)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn observed_insert_update_and_delete_are_accepted_together() {
        let current = BTreeMap::from([("a", 4), ("b", 5)]);
        let reads = BTreeMap::from([("a", Some(4)), ("b", Some(5)), ("c", None)]);
        let writes = BTreeMap::from([("a", Some(1)), ("b", None), ("c", Some(3))]);
        assert_eq!(
            conditional_write_plan(&current, &reads, writes.clone()),
            Ok(writes)
        );
    }
    #[test]
    fn stale_read_only_dependency_rejects_all_writes() {
        let current = BTreeMap::from([("a", 4), ("b", 5)]);
        let reads = BTreeMap::from([("a", Some(4)), ("b", Some(4))]);
        let writes = BTreeMap::from([("a", Some(1))]);
        assert_eq!(
            conditional_write_plan(&current, &reads, writes.clone()),
            Err((WritePlanError::Conflict, writes))
        );
    }
    #[test]
    fn blind_write_is_rejected_and_empty_transaction_is_valid() {
        let writes = BTreeMap::from([("a", Some(1))]);
        assert_eq!(
            conditional_write_plan(&BTreeMap::new(), &BTreeMap::new(), writes.clone()),
            Err((WritePlanError::UnobservedWrite, writes))
        );
        assert_eq!(
            conditional_write_plan::<u8, u8>(&BTreeMap::new(), &BTreeMap::new(), BTreeMap::new()),
            Ok(BTreeMap::new())
        );
    }
}
