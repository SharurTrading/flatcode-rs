//! Sort only visible rows.

/// Sort matching records in place while preserving hidden slots and stable ties.
/// Visibility and key callbacks must be deterministic. Only matching records need to be compared. No record cloning.
pub fn sorted_visible<T, K: Ord>(
    rows: &mut [T],
    visible: impl Fn(&T) -> bool,
    key: impl Fn(&T) -> K,
) {
    let slots: Vec<_> = rows
        .iter()
        .enumerate()
        .filter_map(|(i, row)| visible(row).then_some(i))
        .collect();
    let mut order: Vec<_> = (0..slots.len()).collect();
    order.sort_by_key(|&i| key(&rows[slots[i]]));
    let mut destination = vec![0; slots.len()];
    for (target, source) in order.into_iter().enumerate() {
        destination[source] = target;
    }
    for i in 0..slots.len() {
        while destination[i] != i {
            let other = destination[i];
            rows.swap(slots[i], slots[other]);
            destination.swap(i, other);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rotates_three_out_of_order_visible_rows_and_preserves_stable_ties() {
        let mut rows = [(3, 'a'), (0, 'x'), (1, 'b'), (1, 'c'), (2, 'd')];
        sorted_visible(&mut rows, |r| r.0 != 0, |r| r.0);
        assert_eq!(rows, [(1, 'b'), (0, 'x'), (1, 'c'), (2, 'd'), (3, 'a')]);
    }

    #[test]
    fn matches_a_copying_reference_for_every_visibility_mask() {
        let input = [3, 1, 4, 0, 2];
        for mask in 0..32 {
            let mut rows = input;
            let visible = |v: &u8| mask & (1 << v) != 0;
            let mut sorted: Vec<_> = input.into_iter().filter(visible).collect();
            sorted.sort_unstable();
            let mut iter = sorted.into_iter();
            let expected = input.map(|v| if visible(&v) { iter.next().unwrap() } else { v });
            sorted_visible(&mut rows, visible, |v| *v);
            assert_eq!(rows, expected);
        }
    }
}
