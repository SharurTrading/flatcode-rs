//! Latest record with last write wins.

use crate::latest_by_key::latest_by_key;
use std::collections::BTreeMap;
/// Keep the highest revision per ID and prefer the last occurrence on a tie.
/// Key and revision run once per input in order. Output is sorted by key.
#[must_use]
pub fn last_revision<'a, T, K: Ord, R: Ord>(
    items: &'a [T],
    key: impl FnMut(&'a T) -> K,
    mut revision: impl FnMut(&'a T) -> R,
) -> BTreeMap<K, &'a T> {
    let mut position = 0usize;
    latest_by_key(items, key, |item| {
        let order = position;
        position = position.saturating_add(1);
        (revision(item), order)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn later_equal_revision_wins_but_a_later_older_record_cannot_replace_it() {
        let rows = [
            ("one", 3, "a"),
            ("two", 2, "b"),
            ("one", 3, "c"),
            ("one", 1, "d"),
        ];
        let mut visited = Vec::new();
        let result = last_revision(
            &rows,
            |r| r.0,
            |r| {
                visited.push(r.2);
                r.1
            },
        );
        assert_eq!(visited, ["a", "b", "c", "d"]);
        assert_eq!(
            result,
            BTreeMap::from([("one", &rows[2]), ("two", &rows[1])])
        );
    }

    #[test]
    fn no_records_produce_no_winners() {
        assert!(last_revision(&[] as &[u8], |r| *r, |_| 0).is_empty());
    }
}
