//! Grouped ranking of current records.
//!
//! For versioned catalog rows, `current_top_by_group(&rows, k, |row| row.id,
//! |row| row.revision, |row| row.active, |row| row.category, |row| row.score)`
//! selects the highest-scoring active current records in each category.

use crate::{current_records::current_records, top_k_by_group::top_k_by_group};
use std::collections::BTreeMap;

/// Selects current records, filters them, then returns up to `k` per group.
///
/// A zero `k` returns an empty map without calling any callback. Otherwise,
/// calls `key` then `revision` once per input record, retaining the earliest
/// occurrence of the highest revision per key. Calls `keep` once per resolved
/// record in ascending key order. Calls `group` then `rank` once per retained
/// record in that order. Rejected records leave their keys absent.
/// Keys, revisions, groups and ranks must obey `Ord`. Groups are ascending,
/// and each group's records have descending rank with ascending key order for
/// ties, including at the cutoff. Empty input returns an empty map, and groups
/// with no retained records are absent. All result references borrow from the
/// input slice.
#[must_use]
pub fn current_top_by_group<'a, T, K: Ord, R: Ord, G: Ord, S: Ord>(
    items: &'a [T],
    k: usize,
    key: impl FnMut(&'a T) -> K,
    revision: impl FnMut(&'a T) -> R,
    keep: impl FnMut(&'a T) -> bool,
    mut group: impl FnMut(&'a T) -> G,
    mut rank: impl FnMut(&'a T) -> S,
) -> BTreeMap<G, Vec<&'a T>> {
    if k == 0 {
        return BTreeMap::new();
    }

    let records = current_records(items, key, revision, keep);
    top_k_by_group(&records, k, |&item| group(item), |&item| rank(item))
        .into_iter()
        .map(|(group, records)| (group, records.into_iter().copied().collect()))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[derive(Debug, PartialEq)]
    struct Record {
        id: String,
        revision: i32,
        active: bool,
        category: String,
        score: i32,
    }

    #[test]
    fn contract() {
        let items = [
            ("c", 4, true, "beta", 7),
            ("b", 1, true, "ghost", 100),
            ("d", 0, true, "beta", 12),
            ("a", 4, true, "beta", 7),
            ("b", 2, false, "beta", 100),
            ("a", 4, true, "gamma", 99),
            ("a", 3, true, "ghost", 100),
            ("f", 2, true, "alpha", 2),
            ("f", 1, true, "ghost", 70),
            ("e", 5, false, "gamma", 5),
            ("e", 5, true, "gamma", 200),
            ("g", 2, true, "alpha", 9),
            ("h", 1, true, "alpha", 9),
            ("i", 1, true, "singleton", 1),
        ]
        .map(|(id, revision, active, category, score)| Record {
            id: id.into(),
            revision,
            active,
            category: category.into(),
            score,
        });
        let calls = RefCell::new(Vec::new());
        let select = |k| {
            current_top_by_group(
                &items,
                k,
                |item| {
                    calls.borrow_mut().push(("key", item));
                    item.id.as_str()
                },
                |item| {
                    calls.borrow_mut().push(("revision", item));
                    &item.revision
                },
                |item| {
                    calls.borrow_mut().push(("keep", item));
                    item.active
                },
                |item| {
                    calls.borrow_mut().push(("group", item));
                    item.category.as_str()
                },
                |item| {
                    calls.borrow_mut().push(("rank", item));
                    &item.score
                },
            )
        };
        let selected = select(2);
        assert!(select(0).is_empty());
        let expected_calls: Vec<_> = items
            .iter()
            .flat_map(|item| [("key", item), ("revision", item)])
            .chain([3, 4, 0, 2, 9, 7, 11, 12, 13].map(|index| ("keep", &items[index])))
            .chain(
                [3, 0, 2, 7, 11, 12, 13]
                    .into_iter()
                    .flat_map(|index| [("group", &items[index]), ("rank", &items[index])]),
            )
            .collect();
        assert_eq!(*calls.borrow(), expected_calls);
        assert_eq!(
            selected.keys().copied().collect::<Vec<_>>(),
            ["alpha", "beta", "singleton"]
        );
        assert_eq!(selected["alpha"], [&items[11], &items[12]]);
        assert_eq!(selected["beta"], [&items[2], &items[3]]);
        assert_eq!(selected["singleton"], [&items[13]]);
        assert!(std::ptr::eq(
            selected["beta"][1],
            std::ptr::from_ref(&items[3])
        ));

        let first = select(1);
        assert_eq!(first["alpha"], [&items[11]]);
        assert_eq!(first["beta"], [&items[2]]);
        assert_eq!(first["singleton"], [&items[13]]);
        let all = select(usize::MAX);
        assert_eq!(all["alpha"], [&items[11], &items[12], &items[7]]);
        assert_eq!(all["beta"], [&items[2], &items[3], &items[0]]);
        assert_eq!(all["singleton"], [&items[13]]);
        for items in [&items[..0], &items[..]] {
            assert!(
                current_top_by_group(
                    items,
                    2,
                    |item| item.id.as_str(),
                    |item| &item.revision,
                    |_| false,
                    |item| item.category.as_str(),
                    |item| &item.score,
                )
                .is_empty()
            );
        }
    }
}
