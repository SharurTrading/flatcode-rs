//! Stable ranked offset slice.

use crate::{offset_window::OffsetWindow, ranked_page::RankedPage};
use std::cmp::Reverse;
/// Rank descending and return borrowed rows with the total before slicing.
/// Precheck `offset_window(offset, limit)`. Rank runs once per row. Input order breaks ties.
#[must_use]
pub fn ranked_offset<'a, T: 'a, R: Ord>(
    items: impl IntoIterator<Item = &'a T>,
    mut rank: impl FnMut(&'a T) -> R,
    window: &OffsetWindow,
) -> RankedPage<'a, T> {
    let mut ranked: Vec<_> = items
        .into_iter()
        .map(|row| (Reverse(rank(row)), row))
        .collect();
    ranked.sort_by(|a, b| a.0.cmp(&b.0));
    let total = ranked.len();
    let rows = ranked[window.within(total)]
        .iter()
        .map(|(_, row)| *row)
        .collect();
    RankedPage { rows, total }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn starts_inside_a_tie_and_preserves_the_total() {
        let rows = [("a", 2), ("b", 3), ("c", 2), ("d", 1)];
        let page = ranked_offset(
            &rows,
            |r| r.1,
            &crate::offset_window::offset_window(2, 8).unwrap(),
        );
        assert_eq!(page.rows, [&rows[2], &rows[3]]);
        assert_eq!(page.total, 4);
    }

    #[test]
    fn counts_rows_even_with_an_empty_request() {
        let page = ranked_offset(
            &[1, 2],
            |r| *r,
            &crate::offset_window::offset_window(1, 0).unwrap(),
        );
        assert_eq!(page.total, 2);
        assert_eq!(page.rows, [] as [&i32; 0]);
    }
}
