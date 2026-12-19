//! Sparse count pivot for categorical reports.

use std::collections::BTreeMap;
/// Counts every record in its row and column category.
#[must_use]
pub fn pivot_counts<T, R: Ord, C: Ord>(
    rows: &[T],
    mut row_key: impl FnMut(&T) -> R,
    mut column_key: impl FnMut(&T) -> C,
) -> BTreeMap<R, BTreeMap<C, usize>> {
    let mut pivot = BTreeMap::<R, BTreeMap<C, usize>>::new();
    for record in rows {
        let count = pivot
            .entry(row_key(record))
            .or_default()
            .entry(column_key(record))
            .or_default();
        *count = count.saturating_add(1);
    }
    pivot
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_repeated_coordinates_and_preserves_sparse_cells() {
        assert_eq!(
            pivot_counts(
                &[("a", "open"), ("b", "closed"), ("a", "open")],
                |r| r.0,
                |r| r.1
            ),
            BTreeMap::from([
                ("a", BTreeMap::from([("open", 2)])),
                ("b", BTreeMap::from([("closed", 1)]))
            ])
        );
    }

    #[test]
    fn empty_input_has_no_categories() {
        assert_eq!(
            pivot_counts(&[] as &[(u8, u8)], |r| r.0, |r| r.1),
            BTreeMap::new()
        );
    }

    #[test]
    fn multiple_columns_share_one_row() {
        assert_eq!(
            pivot_counts(&[(1, 2), (1, 3)], |r| r.0, |r| r.1),
            BTreeMap::from([(1, BTreeMap::from([(2, 1), (3, 1)]))])
        );
    }
}
