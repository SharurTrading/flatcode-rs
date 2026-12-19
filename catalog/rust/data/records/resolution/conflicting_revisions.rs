//! Divergent equal revisions.

use std::collections::BTreeMap;
/// Find repeated key and revision pairs whose payloads differ and return all affected positions.
/// Positions are zero based. The caller defines payload equality. Harmless replays produce no conflict.
#[must_use]
pub fn conflicting_revisions<'a, T, K: Ord, R: Ord, V: Eq>(
    items: &'a [T],
    key: impl Fn(&'a T) -> K,
    revision: impl Fn(&'a T) -> R,
    payload: impl Fn(&'a T) -> V,
) -> BTreeMap<(K, R), Vec<usize>> {
    let mut groups = BTreeMap::<_, Vec<usize>>::new();
    for (position, item) in items.iter().enumerate() {
        groups
            .entry((key(item), revision(item)))
            .or_default()
            .push(position);
    }
    groups.retain(|_, positions| {
        let Some((&first, rest)) = positions.split_first() else {
            return false;
        };
        let initial = payload(&items[first]);
        rest.iter().any(|&index| payload(&items[index]) != initial)
    });
    groups
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn includes_all_positions_once_one_payload_diverges() {
        let rows = [
            (1, 2, "a"),
            (1, 2, "a"),
            (2, 2, "b"),
            (1, 3, "b"),
            (1, 2, "b"),
        ];
        assert_eq!(
            conflicting_revisions(&rows, |r| r.0, |r| r.1, |r| r.2),
            BTreeMap::from([((1, 2), vec![0, 1, 4])])
        );
    }

    #[test]
    fn identical_replays_are_harmless() {
        assert_eq!(
            conflicting_revisions(&[7, 7], |_| 0, |_| 2, |r| *r),
            BTreeMap::new()
        );
    }
}
