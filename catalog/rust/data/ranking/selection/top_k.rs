//! Deterministic ranking with a bounded result size.

/// Returns up to `k` references to the highest-ranked elements.
///
/// Results are in descending order by the key returned from `rank`, using its
/// `Ord` implementation. Ties preserve input order, including at the cutoff.
/// A nonzero `k` calls `rank` once per element in input order. A zero `k` returns
/// an empty result without calling `rank`. When `k` exceeds the input length,
/// all elements are returned in rank order.
#[must_use]
pub fn top_k<'a, T, K: Ord>(
    items: &'a [T],
    k: usize,
    mut rank: impl FnMut(&'a T) -> K,
) -> Vec<&'a T> {
    if k == 0 {
        return Vec::new();
    }

    let mut ranked: Vec<_> = items.iter().map(|item| (rank(item), item)).collect();
    ranked.sort_by(|left, right| right.0.cmp(&left.0));
    ranked.into_iter().take(k).map(|(_, item)| item).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ranks_once_per_item_and_keeps_input_order_for_ties() {
        let items = [("first", 5), ("second", 9), ("third", 5), ("fourth", 2)];
        let mut visited = Vec::new();
        let selected = top_k(&items, 2, |item| {
            visited.push(item);
            item.1
        });
        assert_eq!(visited, items.iter().collect::<Vec<_>>());
        assert_eq!(selected, [&items[1], &items[0]]);
        assert!(std::ptr::eq(selected[1], std::ptr::from_ref(&items[0])));
    }

    #[test]
    fn supports_oversized_and_empty_selections() {
        let items = [("first", 5), ("second", 9), ("third", 5), ("fourth", 2)];
        assert_eq!(
            top_k(&items, usize::MAX, |item| item.1),
            [&items[1], &items[0], &items[2], &items[3]]
        );
        assert_eq!(top_k(&items, 1, |_| 0), [&items[0]]);
        assert_eq!(top_k(&[] as &[u8], 5, |item| *item), [] as [&u8; 0]);
    }

    #[test]
    fn zero_selection_does_not_visit_items() {
        let items = [("first", 5), ("second", 9), ("third", 5), ("fourth", 2)];
        let mut visited = Vec::new();
        assert_eq!(
            top_k(&items, 0, |item| visited.push(item)),
            [] as [&(&str, i32); 0]
        );
        assert_eq!(visited, [] as [&(&str, i32); 0]);
    }

    #[test]
    fn supports_borrowed_rank_keys() {
        let owned = [String::from("a"), String::from("b")];
        assert_eq!(top_k(&owned, 1, String::as_str), [&owned[1]]);
    }
}
