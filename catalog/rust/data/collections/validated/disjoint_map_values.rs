//! Borrow several distinct values from an ordered map simultaneously while preserving the caller's key order.

use std::collections::BTreeMap;

/// Why the requested disjoint keyed selection failed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MapSelectionError {
    /// Request count exceeds caller budget.
    Budget,
    /// Selection storage cannot be allocated.
    Capacity,
    /// Requested key at this input position did not exist.
    Missing(usize),
    /// Request contains the same key twice.
    Duplicate {
        /// First request position.
        first: usize,
        /// Repeated request position.
        repeated: usize,
    },
}

/// Simultaneous mutable map-value borrows in requested key order.
pub struct DisjointMapValues<'a, V> {
    values: Vec<(usize, &'a mut V)>,
}

impl<'a, V> DisjointMapValues<'a, V> {
    /// Validate all keys, then borrow their distinct values.
    ///
    /// # Errors
    /// Reports budget, allocation failure, missing keys or duplicate requests.
    pub fn new<K: Ord>(
        map: &'a mut BTreeMap<K, V>,
        keys: &[K],
        max_keys: usize,
    ) -> Result<Self, MapSelectionError> {
        if keys.len() > max_keys {
            return Err(MapSelectionError::Budget);
        }
        let mut order = Vec::new();
        order
            .try_reserve_exact(keys.len())
            .map_err(|_| MapSelectionError::Capacity)?;
        order.extend(0..keys.len());
        order.sort_unstable_by(|&a, &b| keys[a].cmp(&keys[b]).then(a.cmp(&b)));
        for pair in order.windows(2) {
            if keys[pair[0]] == keys[pair[1]] {
                return Err(MapSelectionError::Duplicate {
                    first: pair[0],
                    repeated: pair[1],
                });
            }
        }
        for (position, key) in keys.iter().enumerate() {
            if !map.contains_key(key) {
                return Err(MapSelectionError::Missing(position));
            }
        }
        let mut values = Vec::new();
        values
            .try_reserve_exact(order.len())
            .map_err(|_| MapSelectionError::Capacity)?;
        let mut requested = order.into_iter();
        let mut current = requested.next();
        for (key, value) in map.iter_mut() {
            let Some(position) = current else {
                break;
            };
            if key == &keys[position] {
                values.push((position, value));
                current = requested.next();
            }
        }
        if let Some(position) = current {
            return Err(MapSelectionError::Missing(position));
        }
        values.sort_unstable_by_key(|(position, _)| *position);
        Ok(Self { values })
    }

    /// Iterate values mutably in caller-specified key order.
    pub fn iter_mut(&mut self) -> impl Iterator<Item = &mut V> {
        self.values.iter_mut().map(|(_, value)| &mut **value)
    }

    /// Consume the selection and yield original mutable map-value references.
    pub fn into_values(self) -> impl Iterator<Item = &'a mut V> {
        self.values.into_iter().map(|(_, value)| value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn borrows_distinct_map_values_in_requested_order() {
        let mut map = BTreeMap::from([
            ("a", String::from("A")),
            ("b", String::from("B")),
            ("c", String::from("C")),
        ]);
        {
            let selected = DisjointMapValues::new(&mut map, &["c", "a"], 2).expect("distinct");
            let mut values = selected.into_values();
            let first = values.next().expect("first");
            let second = values.next().expect("second");
            first.push('1');
            second.push('2');
        }
        assert_eq!(map.get("a").map(String::as_str), Some("A2"));
        assert_eq!(map.get("b").map(String::as_str), Some("B"));
        assert_eq!(map.get("c").map(String::as_str), Some("C1"));
    }

    #[test]
    fn distinguishes_missing_duplicate_and_budget_errors() {
        let mut map = BTreeMap::from([(1, 4), (2, 5)]);
        assert_eq!(
            DisjointMapValues::new(&mut map, &[1, 3], 2).err(),
            Some(MapSelectionError::Missing(1))
        );
        assert_eq!(
            DisjointMapValues::new(&mut map, &[2, 2], 2).err(),
            Some(MapSelectionError::Duplicate {
                first: 0,
                repeated: 1
            })
        );
        assert_eq!(
            DisjointMapValues::new(&mut map, &[1, 2], 1).err(),
            Some(MapSelectionError::Budget)
        );
        assert_eq!(map, BTreeMap::from([(1, 4), (2, 5)]));
    }
}
