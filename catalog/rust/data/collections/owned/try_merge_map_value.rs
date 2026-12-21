//! Insert a missing owned map value or replace an existing value only after successful borrowed merge.

use std::collections::BTreeMap;

/// Rejected keyed merge preserving original submitted ownership.
#[derive(Debug, PartialEq, Eq)]
pub struct MergeValueError<K, V, E> {
    /// Original incoming key.
    pub key: K,
    /// Original incoming payload.
    pub incoming: V,
    /// Merge failure.
    pub cause: E,
}

/// Insert a missing entry or commit a successfully merged value.
///
/// The merge must not mutate the borrowed inputs through interior mutability.
///
/// # Errors
/// A failed merge returns the submitted key and incoming value, leaving the original entry unchanged.
pub fn try_merge_map_value<K: Ord, V, E>(
    map: &mut BTreeMap<K, V>,
    key: K,
    incoming: V,
    merge: impl FnOnce(&V, &V) -> Result<V, E>,
) -> Result<Option<V>, MergeValueError<K, V, E>> {
    if let Some(stored) = map.get_mut(&key) {
        match merge(stored, &incoming) {
            Ok(candidate) => Ok(Some(std::mem::replace(stored, candidate))),
            Err(cause) => Err(MergeValueError {
                key,
                incoming,
                cause,
            }),
        }
    } else {
        map.insert(key, incoming);
        Ok(None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn commits_successful_borrowed_merge_and_returns_previous_value() {
        let mut map = BTreeMap::from([(1, String::from("old"))]);
        let result = try_merge_map_value(&mut map, 1, String::from("new"), |old, new| {
            Ok::<_, ()>(format!("{old}:{new}"))
        });
        assert_eq!(result, Ok(Some(String::from("old"))));
        assert_eq!(map.get(&1).map(String::as_str), Some("old:new"));
    }

    #[test]
    fn failed_merge_preserves_original_and_returns_incoming_ownership() {
        let mut map = BTreeMap::from([(String::from("key"), String::from("old"))]);
        let result = try_merge_map_value(
            &mut map,
            String::from("key"),
            String::from("new"),
            |_, _| Err("reject"),
        );
        assert_eq!(
            result,
            Err(MergeValueError {
                key: String::from("key"),
                incoming: String::from("new"),
                cause: "reject"
            })
        );
        assert_eq!(map.get("key").map(String::as_str), Some("old"));
    }

    #[test]
    fn vacant_entry_inserts_without_invoking_merge() {
        let mut map = BTreeMap::new();
        let result = try_merge_map_value(&mut map, 1, 7, |_, _| -> Result<u8, ()> {
            panic!("vacant")
        });
        assert_eq!(result, Ok(None));
        assert_eq!(map.get(&1), Some(&7));
    }
}
