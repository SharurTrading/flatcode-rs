//! Rename a record key with collision handling and ownership preservation.
use std::collections::BTreeMap;

/// Why a rename could not take effect.
#[derive(Debug, PartialEq, Eq)]
pub enum RenameError<K> {
    /// Source is absent.
    Missing(K),
    /// Destination is occupied by a different record.
    Occupied(K),
}

/// Moves a record to a new key; renaming to the same existing key is a no-op.
/// # Errors
/// Returns the destination key on missing source or occupied destination.
pub fn record_rename<K: Ord, V>(
    records: &mut BTreeMap<K, V>,
    old: &K,
    new: K,
) -> Result<(), RenameError<K>> {
    if !records.contains_key(old) {
        return Err(RenameError::Missing(new));
    }
    if *old == new {
        return Ok(());
    }
    if records.contains_key(&new) {
        return Err(RenameError::Occupied(new));
    }
    let Some(value) = records.remove(old) else {
        return Err(RenameError::Missing(new));
    };
    records.insert(new, value);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn moves_owned_payload_to_unoccupied_destination() {
        let mut records = BTreeMap::from([("a", String::from("payload"))]);
        let address = records.get("a").expect("source").as_ptr();
        assert_eq!(record_rename(&mut records, &"a", "b"), Ok(()));
        assert!(!records.contains_key("a"));
        assert_eq!(records.get("b").expect("destination").as_ptr(), address);
    }
    #[test]
    fn same_existing_key_is_no_op() {
        let mut records = BTreeMap::from([("a", 1)]);
        assert_eq!(record_rename(&mut records, &"a", "a"), Ok(()));
        assert_eq!(records, BTreeMap::from([("a", 1)]));
    }
    #[test]
    fn collision_or_missing_source_preserves_records() {
        let mut records = BTreeMap::from([("a", 1), ("b", 2)]);
        assert_eq!(
            record_rename(&mut records, &"a", "b"),
            Err(RenameError::Occupied("b"))
        );
        assert_eq!(
            record_rename(&mut records, &"c", "c"),
            Err(RenameError::Missing("c"))
        );
        assert_eq!(records, BTreeMap::from([("a", 1), ("b", 2)]));
    }
}
