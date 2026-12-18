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

    #[test]
    fn contract() {
        let items = [
            ("b", 2, "low"),
            ("a", 8, "first"),
            ("b", 7, "high"),
            ("a", 8, "second"),
            ("b", 7, "later"),
            ("a", 8, "third"),
            ("c", 0, "single"),
        ];
        let calls = RefCell::new(Vec::new());
        let selected = top_k_by_group(
            &items,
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
        let expected_calls: Vec<_> = items
            .iter()
            .flat_map(|item| [("group", item), ("rank", item)])
            .collect();
        assert_eq!(*calls.borrow(), expected_calls);
        assert_eq!(
            selected.keys().copied().collect::<Vec<_>>(),
            ["a", "b", "c"]
        );
        assert_eq!(selected["a"], [&items[1], &items[3]]);
        assert_eq!(selected["b"], [&items[2], &items[4]]);
        assert_eq!(selected["c"], [&items[6]]);
        assert!(std::ptr::eq(
            selected["a"][0],
            std::ptr::from_ref(&items[1])
        ));
        assert_eq!(
            top_k_by_group(&items, usize::MAX, |item| item.0, |item| item.1)["b"],
            [&items[2], &items[4], &items[0]]
        );
        assert_eq!(
            top_k_by_group(&items, 1, |item| item.0, |item| item.1)["a"],
            [&items[1]]
        );
        assert!(top_k_by_group(&[] as &[u8], 1, |item| *item, |item| *item).is_empty());
        assert!(
            top_k_by_group(
                &items,
                0,
                |item| calls.borrow_mut().push(("group", item)),
                |item| calls.borrow_mut().push(("rank", item))
            )
            .is_empty()
        );
        assert_eq!(*calls.borrow(), expected_calls);

        let owned = [
            (String::from("key"), String::from("b")),
            (String::from("key"), String::from("c")),
        ];
        let selected = top_k_by_group(&owned, 1, |item| item.0.as_str(), |item| item.1.as_str());
        assert_eq!(selected["key"], [&owned[1]]);
    }
}
