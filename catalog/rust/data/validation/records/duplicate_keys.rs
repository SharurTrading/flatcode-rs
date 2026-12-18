//! Reporting all duplicate key groups in an imported record batch.

use std::collections::BTreeMap;

/// Finds keys repeated in the input, returning all their zero-based row positions
/// in input order, grouped by ascending key.
#[must_use]
pub fn duplicate_keys<'a, T, K: Ord>(
    rows: &'a [T],
    mut key: impl FnMut(&'a T) -> K,
) -> BTreeMap<K, Vec<usize>> {
    let mut groups = BTreeMap::<K, Vec<usize>>::new();
    for (index, row) in rows.iter().enumerate() {
        groups.entry(key(row)).or_default().push(index);
    }
    groups.retain(|_, indices| indices.len() > 1);
    groups
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn returns_repeated_keys_with_all_row_positions() {
        let rows = [
            ("b", 1),
            ("a", 2),
            ("b", 3),
            ("a", 4),
            ("b", 5),
            ("single", 6),
        ];
        assert_eq!(
            duplicate_keys(&rows, |row| row.0),
            BTreeMap::from([("a", vec![1, 3]), ("b", vec![0, 2, 4])])
        );
    }

    #[test]
    fn singleton_and_empty_input_have_no_duplicate_keys() {
        let rows = [
            ("b", 1),
            ("a", 2),
            ("b", 3),
            ("a", 4),
            ("b", 5),
            ("single", 6),
        ];
        assert!(duplicate_keys(&rows[..1], |row| row.0).is_empty());
        assert!(duplicate_keys(&rows[..0], |row| row.0).is_empty());
    }
}
