//! Stable grouping by a caller-supplied key.

use std::collections::BTreeMap;

/// Groups references to input elements by their computed keys.
///
/// Calls `key` exactly once per element in input order. Map keys are ordered
/// according to `Ord`, and each group's elements retain their input order,
/// including repeated elements. Empty input returns an empty map. Returned
/// element references borrow from the input directly.
#[must_use]
pub fn group_by_key<'a, T, K: Ord>(
    items: &'a [T],
    mut key: impl FnMut(&'a T) -> K,
) -> BTreeMap<K, Vec<&'a T>> {
    let mut groups = BTreeMap::<K, Vec<&T>>::new();
    for item in items {
        groups.entry(key(item)).or_default().push(item);
    }
    groups
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn groups_borrowed_items_by_sorted_key_in_input_order() {
        let items = [("b", 2), ("a", 4), ("b", 1), ("b", 2)];
        let mut visited = Vec::new();
        let grouped = group_by_key(&items, |item| {
            visited.push(item);
            item.0
        });
        assert_eq!(visited, items.iter().collect::<Vec<_>>());
        assert_eq!(grouped.keys().copied().collect::<Vec<_>>(), ["a", "b"]);
        assert_eq!(grouped["a"], [&items[1]]);
        assert_eq!(grouped["b"], [&items[0], &items[2], &items[3]]);
        assert!(std::ptr::eq(grouped["b"][2], std::ptr::from_ref(&items[3])));
    }

    #[test]
    fn empty_input_has_no_groups() {
        assert!(group_by_key(&[] as &[u8], |item| *item).is_empty());
    }

    #[test]
    fn borrows_keys_from_owned_items() {
        let owned = [String::from("first"), String::from("second")];
        let borrowed_keys = group_by_key(&owned, String::as_str);
        assert_eq!(borrowed_keys["second"], [&owned[1]]);
    }
}
