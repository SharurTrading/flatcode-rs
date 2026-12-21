//! Access an existing owned map entry or construct its missing value through the fallible entry API.

use std::collections::{BTreeMap, btree_map::Entry};

/// Whether the returned entry was already present.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EntryStatus {
    /// Returned the existing stored value.
    Existing,
    /// Constructed and inserted a new value.
    Inserted,
}

/// Construction failure retaining original vacant key.
#[derive(Debug, PartialEq, Eq)]
pub struct EntryBuildError<K, E> {
    /// Original supplied key.
    pub key: K,
    /// Constructor failure.
    pub cause: E,
}

/// Borrow a live entry, constructing it only when absent.
///
/// The constructor must keep the supplied key and its ordering-relevant state unchanged.
///
/// # Errors
/// Preserves the vacant key and construction error without modifying the map.
pub fn try_map_entry<K: Ord, V, E>(
    map: &mut BTreeMap<K, V>,
    key: K,
    make: impl FnOnce(&K) -> Result<V, E>,
) -> Result<(&mut V, EntryStatus), EntryBuildError<K, E>> {
    match map.entry(key) {
        Entry::Occupied(entry) => Ok((entry.into_mut(), EntryStatus::Existing)),
        Entry::Vacant(entry) => match make(entry.key()) {
            Ok(value) => Ok((entry.insert(value), EntryStatus::Inserted)),
            Err(cause) => Err(EntryBuildError {
                key: entry.into_key(),
                cause,
            }),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn constructs_vacant_entry_and_borrows_live_value() {
        let mut map = BTreeMap::new();
        let (value, status) =
            try_map_entry(&mut map, String::from("key"), |key| Ok::<_, ()>(key.len()))
                .expect("inserted");
        assert_eq!(status, EntryStatus::Inserted);
        *value = 7;
        assert_eq!(map.get("key"), Some(&7));
    }

    #[test]
    fn occupied_entry_does_not_run_constructor() {
        let mut map = BTreeMap::from([(1, 4)]);
        let (value, status) =
            try_map_entry(&mut map, 1, |_| -> Result<i32, ()> { panic!("not vacant") })
                .expect("existing");
        assert_eq!((*value, status), (4, EntryStatus::Existing));
    }

    #[test]
    fn construction_failure_returns_owned_key_and_preserves_map() {
        let mut map = BTreeMap::<String, u8>::new();
        let result = try_map_entry(&mut map, String::from("key"), |_| Err("failed"));
        assert_eq!(
            result,
            Err(EntryBuildError {
                key: String::from("key"),
                cause: "failed"
            })
        );
        assert!(map.is_empty());
    }
}
