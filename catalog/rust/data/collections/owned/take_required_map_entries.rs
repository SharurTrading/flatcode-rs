//! Extract a complete required set of owned map values in requested order after validating all required keys.

use std::collections::BTreeMap;

/// Why a requested entry extraction was rejected.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TakeEntriesError {
    /// Requested key count exceeds caller budget.
    Budget,
    /// Temporary position or result storage could not be allocated.
    Capacity,
    /// Requested key at this input position is missing.
    Missing(usize),
    /// Key repeats an earlier requested key.
    Duplicate {
        /// First occurrence position.
        first: usize,
        /// Repeated occurrence position.
        repeated: usize,
    },
}

/// Remove all requested values in original request order after preflight.
///
/// # Errors
/// Reports key budget, allocation, duplicate request and missing key without removing any values.
pub fn take_required_map_entries<K: Ord, V>(
    map: &mut BTreeMap<K, V>,
    keys: &[K],
    max_keys: usize,
) -> Result<Vec<V>, TakeEntriesError> {
    if keys.len() > max_keys {
        return Err(TakeEntriesError::Budget);
    }
    let mut positions = Vec::new();
    positions
        .try_reserve_exact(keys.len())
        .map_err(|_| TakeEntriesError::Capacity)?;
    positions.extend(0..keys.len());
    positions.sort_unstable_by(|&a, &b| keys[a].cmp(&keys[b]).then(a.cmp(&b)));
    for pair in positions.windows(2) {
        if keys[pair[0]] == keys[pair[1]] {
            return Err(TakeEntriesError::Duplicate {
                first: pair[0],
                repeated: pair[1],
            });
        }
    }
    for (position, key) in keys.iter().enumerate() {
        if !map.contains_key(key) {
            return Err(TakeEntriesError::Missing(position));
        }
    }
    let mut output = Vec::new();
    output
        .try_reserve_exact(keys.len())
        .map_err(|_| TakeEntriesError::Capacity)?;
    for (position, key) in keys.iter().enumerate() {
        let value = map.remove(key).ok_or(TakeEntriesError::Missing(position))?;
        output.push(value);
    }
    Ok(output)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_owned_values_in_request_order() {
        let mut map = BTreeMap::from([
            (1, String::from("a")),
            (2, String::from("b")),
            (3, String::from("c")),
        ]);
        assert_eq!(
            take_required_map_entries(&mut map, &[3, 1], 2),
            Ok(vec![String::from("c"), String::from("a")])
        );
        assert_eq!(map, BTreeMap::from([(2, String::from("b"))]));
    }

    #[test]
    fn distinguishes_missing_and_duplicate_requests_without_partial_mutation() {
        let mut map = BTreeMap::from([(1, 4), (2, 5)]);
        assert_eq!(
            take_required_map_entries(&mut map, &[1, 3], 2),
            Err(TakeEntriesError::Missing(1))
        );
        assert_eq!(
            take_required_map_entries(&mut map, &[2, 2], 2),
            Err(TakeEntriesError::Duplicate {
                first: 0,
                repeated: 1
            })
        );
        assert_eq!(
            take_required_map_entries(&mut map, &[1, 2], 1),
            Err(TakeEntriesError::Budget)
        );
        assert_eq!(map, BTreeMap::from([(1, 4), (2, 5)]));
    }
}
