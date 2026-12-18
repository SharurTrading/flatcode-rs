//! Current records selected by key, revision and caller-supplied visibility.
//!
//! For catalog rows, use `current_records(&rows, |row| row.id,
//! |row| row.revision, |row| row.active)` to select the active current rows.

use crate::latest_by_key::latest_by_key;

/// Returns references to the current records that satisfy `keep`.
///
/// Calls `key` then `revision` once per element in input order, selecting the
/// highest revision for each key, with the earliest input element winning ties.
/// Keys and revisions must obey `Ord`.
/// Calls `keep` once per selected record in ascending key order, after resolving
/// all revisions. Rejected records leave their keys absent. The result preserves
/// ascending key order and borrows directly from the input. Empty input returns
/// an empty vector without calling any callback.
#[must_use]
pub fn current_records<'a, T, K: Ord, R: Ord>(
    items: &'a [T],
    key: impl FnMut(&'a T) -> K,
    revision: impl FnMut(&'a T) -> R,
    mut keep: impl FnMut(&'a T) -> bool,
) -> Vec<&'a T> {
    latest_by_key(items, key, revision)
        .into_values()
        .filter(|item| keep(item))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    fn sample_records() -> [(&'static str, i32, bool); 8] {
        [
            ("c", 1, true),
            ("b", 2, false),
            ("a", 5, true),
            ("c", 2, true),
            ("b", 2, true),
            ("a", 5, false),
            ("d", 1, true),
            ("d", 3, false),
        ]
    }

    #[test]
    fn filters_only_latest_revision_per_key_and_preserves_first_tie() {
        let records = sample_records();
        let calls = RefCell::new(Vec::new());
        let current = current_records(
            &records,
            |item| {
                calls.borrow_mut().push(("key", item));
                item.0
            },
            |item| {
                calls.borrow_mut().push(("revision", item));
                item.1
            },
            |item| {
                calls.borrow_mut().push(("keep", item));
                item.2
            },
        );
        let expected_calls: Vec<_> = records
            .iter()
            .flat_map(|item| [("key", item), ("revision", item)])
            .chain([2, 1, 3, 7].map(|index| ("keep", &records[index])))
            .collect();
        assert_eq!(*calls.borrow(), expected_calls);
        assert_eq!(current, [&records[2], &records[3]]);
        assert!(std::ptr::eq(current[0], std::ptr::from_ref(&records[2])));
    }

    #[test]
    fn empty_or_fully_excluded_input_produces_no_records() {
        let records = sample_records();
        assert_eq!(
            current_records(&records, |item| item.0, |item| item.1, |_| false),
            [] as [&(&str, i32, bool); 0]
        );
        assert_eq!(
            current_records(&records[..0], |item| item.0, |item| item.1, |_| true),
            [] as [&(&str, i32, bool); 0]
        );
    }

    #[test]
    fn supports_borrowed_key_and_revision_values() {
        let owned = [
            (String::from("id"), String::from("a")),
            (String::from("id"), String::from("b")),
        ];
        assert_eq!(
            current_records(
                &owned,
                |item| item.0.as_str(),
                |item| item.1.as_str(),
                |_| true,
            ),
            [&owned[1]]
        );
    }
}
