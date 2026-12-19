//! Selection after filtering.

/// Keep a visible selection by identity or choose its closest visible neighbor.
/// Rows have unique keys. Prefer the following row at equal distance. A missing key falls back to the first visible row.
#[must_use]
pub fn visible_selection<'a, T, K: Eq>(
    rows: &'a [T],
    selected: Option<&K>,
    key: impl Fn(&T) -> K,
    visible: impl Fn(&T) -> bool,
) -> Option<&'a T> {
    let anchor = selected
        .and_then(|id| rows.iter().position(|r| key(r) == *id))
        .unwrap_or_default();
    rows.iter()
        .enumerate()
        .filter(|(_, r)| visible(r))
        .min_by_key(|(pos, _)| (pos.abs_diff(anchor), *pos < anchor))
        .map(|(_, row)| row)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preserves_a_visible_selection_and_prefers_the_next_visible_neighbor() {
        let rows = [1, 2, 3, 4];
        for (selected, expected) in [(1, 1), (2, 3), (4, 3), (9, 1)] {
            assert_eq!(
                visible_selection(&rows, Some(&selected), |r| *r, |r| *r % 2 == 1),
                Some(&expected)
            );
        }
    }

    #[test]
    fn no_matching_rows_leave_no_selection() {
        assert_eq!(visible_selection(&[1], None, |r| *r, |_| false), None);
    }
}
