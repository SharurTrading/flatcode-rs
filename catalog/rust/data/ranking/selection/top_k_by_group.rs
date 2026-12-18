//! Bounded, deterministic ranking within caller-supplied groups.

use std::collections::BTreeMap;

/// Returns up to `k` highest-ranked element references in each group.
///
/// Map keys are ordered by `Ord`. Each group's references are ordered by
/// descending rank, with ties retaining input order, including at the cutoff.
/// Nonzero `k` calls `group` then `rank` once per element in input order.
/// Zero `k` returns an empty map without calling either callback. Empty input
/// returns an empty map. All references borrow directly from the input.
#[must_use]
pub fn top_k_by_group<'a, T, K: Ord, R: Ord>(
    items: &'a [T],
    k: usize,
    mut group: impl FnMut(&'a T) -> K,
    mut rank: impl FnMut(&'a T) -> R,
) -> BTreeMap<K, Vec<&'a T>> {
    if k == 0 {
        return BTreeMap::new();
    }

    let mut groups = BTreeMap::<K, Vec<(R, &T)>>::new();
    for item in items {
        groups
            .entry(group(item))
            .or_default()
            .push((rank(item), item));
    }
    groups
        .into_iter()
        .map(|(key, mut ranked)| {
            ranked.sort_by(|left, right| right.0.cmp(&left.0));
            let selected = ranked.into_iter().take(k).map(|(_, item)| item).collect();
            (key, selected)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    fn sample_records() -> [(&'static str, i32, &'static str); 7] {
        [
            ("b", 2, "low"),
            ("a", 8, "first"),
            ("b", 7, "high"),
            ("a", 8, "second"),
            ("b", 7, "later"),
            ("a", 8, "third"),
            ("c", 0, "single"),
        ]
    }

    #[test]
    fn ranks_each_group_with_input_order_for_ties() {
        let records = sample_records();
        let calls = RefCell::new(Vec::new());
        let selected = top_k_by_group(
            &records,
            2,
            |item| {
                calls.borrow_mut().push(("group", item));
                item.0
            },
            |item| {
                calls.borrow_mut().push(("rank", item));
                item.1
            },
        );
        let expected_calls: Vec<_> = records
            .iter()
            .flat_map(|item| [("group", item), ("rank", item)])
            .collect();
        assert_eq!(*calls.borrow(), expected_calls);
        assert_eq!(
            selected.keys().copied().collect::<Vec<_>>(),
            ["a", "b", "c"]
        );
        assert_eq!(selected["a"], [&records[1], &records[3]]);
        assert_eq!(selected["b"], [&records[2], &records[4]]);
        assert_eq!(selected["c"], [&records[6]]);
        assert!(std::ptr::eq(
            selected["a"][0],
            std::ptr::from_ref(&records[1])
        ));
    }

    #[test]
    fn supports_oversized_singleton_and_empty_selections() {
        let records = sample_records();
        assert_eq!(
            top_k_by_group(&records, usize::MAX, |item| item.0, |item| item.1)["b"],
            [&records[2], &records[4], &records[0]]
        );
        assert_eq!(
            top_k_by_group(&records, 1, |item| item.0, |item| item.1)["a"],
            [&records[1]]
        );
        assert!(top_k_by_group(&[] as &[u8], 1, |item| *item, |item| *item).is_empty());
    }

    #[test]
    fn zero_selection_does_not_call_group_or_rank_functions() {
        let records = sample_records();
        let calls = RefCell::new(Vec::new());
        assert!(
            top_k_by_group(
                &records,
                0,
                |item| calls.borrow_mut().push(("group", item)),
                |item| calls.borrow_mut().push(("rank", item))
            )
            .is_empty()
        );
        assert!(calls.borrow().is_empty());
    }

    #[test]
    fn supports_borrowed_group_and_rank_keys() {
        let owned = [
            (String::from("key"), String::from("b")),
            (String::from("key"), String::from("c")),
        ];
        let selected = top_k_by_group(&owned, 1, |item| item.0.as_str(), |item| item.1.as_str());
        assert_eq!(selected["key"], [&owned[1]]);
    }
}
