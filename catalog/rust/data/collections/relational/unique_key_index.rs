//! Unique lookup with duplicate position diagnostics.

use std::collections::BTreeMap;

/// Positions of conflicting records, in input order.
#[derive(Debug, PartialEq, Eq)]
pub struct DuplicatePosition {
    /// Position of the first record.
    pub first: usize,
    /// Position of the repeated record.
    pub repeated: usize,
}

/// Indexes each record by its caller-defined key.
///
/// # Errors
/// Returns the first duplicate's two positions.
pub fn unique_key_index<T, K: Ord>(
    rows: &[T],
    mut key: impl FnMut(&T) -> K,
) -> Result<BTreeMap<K, usize>, DuplicatePosition> {
    let mut index = BTreeMap::new();
    for (position, row) in rows.iter().enumerate() {
        match index.entry(key(row)) {
            std::collections::btree_map::Entry::Vacant(entry) => {
                entry.insert(position);
            }
            std::collections::btree_map::Entry::Occupied(entry) => {
                return Err(DuplicatePosition {
                    first: *entry.get(),
                    repeated: position,
                });
            }
        }
    }
    Ok(index)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn indexes_original_positions() {
        assert_eq!(
            unique_key_index(&["west", "east"], |city| *city),
            Ok(BTreeMap::from([("east", 1), ("west", 0)]))
        );
    }

    #[test]
    fn detects_repeat_after_another_record() {
        assert_eq!(
            unique_key_index(&["a", "b", "a"], |city| *city),
            Err(DuplicatePosition {
                first: 0,
                repeated: 2
            })
        );
    }

    #[test]
    fn indexes_empty_input() {
        assert_eq!(
            unique_key_index(&[] as &[u32], |id| *id),
            Ok(BTreeMap::new())
        );
    }
}
