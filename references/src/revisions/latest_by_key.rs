//! Latest-revision selection by a caller-supplied key.

use std::collections::{BTreeMap, btree_map::Entry};

/// Selects a reference to the highest-revision element for each key.
///
/// Revisions are compared using `Ord`. For equal highest revisions, the
/// earliest input element wins. Both callbacks are called once per element,
/// key first and revision second, in input order. Map keys are ordered by
/// `Ord`, and element references borrow directly from the input.
/// Empty input returns an empty map.
#[must_use]
pub fn latest_by_key<'a, T, K: Ord, R: Ord>(
    items: &'a [T],
    mut key: impl FnMut(&'a T) -> K,
    mut revision: impl FnMut(&'a T) -> R,
) -> BTreeMap<K, &'a T> {
    let mut latest = BTreeMap::<K, (R, &T)>::new();
    for item in items {
        let item_key = key(item);
        let item_revision = revision(item);
        match latest.entry(item_key) {
            Entry::Vacant(entry) => {
                entry.insert((item_revision, item));
            }
            Entry::Occupied(mut entry) => {
                if item_revision > entry.get().0 {
                    entry.insert((item_revision, item));
                }
            }
        }
    }
    latest
        .into_iter()
        .map(|(key, (_, item))| (key, item))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn chooses_latest_revision_per_sorted_key_and_first_on_ties() {
        let records = [
            ("b", 2, "old"),
            ("a", 8, "earliest"),
            ("b", 5, "latest"),
            ("a", 3, "older"),
            ("b", 5, "tie"),
            ("a", 8, "tie"),
            ("c", 0, "single"),
        ];
        let calls = RefCell::new(Vec::new());
        let latest = latest_by_key(
            &records,
            |item| {
                calls.borrow_mut().push(("key", item));
                item.0
            },
            |item| {
                calls.borrow_mut().push(("revision", item));
                item.1
            },
        );
        let expected_calls: Vec<_> = records
            .iter()
            .flat_map(|item| [("key", item), ("revision", item)])
            .collect();
        assert_eq!(*calls.borrow(), expected_calls);
        assert_eq!(latest.keys().copied().collect::<Vec<_>>(), ["a", "b", "c"]);
        assert!(std::ptr::eq(latest["a"], std::ptr::from_ref(&records[1])));
        assert!(std::ptr::eq(latest["b"], std::ptr::from_ref(&records[2])));
        assert!(std::ptr::eq(latest["c"], std::ptr::from_ref(&records[6])));
    }

    #[test]
    fn empty_input_produces_no_latest_records() {
        assert!(latest_by_key(&[] as &[u8], |item| *item, |item| *item).is_empty());
    }

    #[test]
    fn supports_borrowed_key_and_revision_values() {
        let owned = [
            (String::from("key"), String::from("b")),
            (String::from("key"), String::from("c")),
        ];
        let latest = latest_by_key(&owned, |item| item.0.as_str(), |item| item.1.as_str());
        assert_eq!(latest["key"], &owned[1]);
    }
}
