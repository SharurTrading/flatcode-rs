//! Stable descending ranking and zero-based pagination of borrowed records.
//!
//! For scored rows, `ranked_page(&rows, |row| row.score, 0, size)` selects the
//! highest-scoring first page given a positive `size`.

use crate::page_range::page_range;
use std::num::NonZeroUsize;

/// A requested page of ranked references and the total number of input rows.
#[derive(Debug, PartialEq, Eq)]
pub struct RankedPage<'a, T> {
    /// The references on the requested page in rank order.
    pub rows: Vec<&'a T>,
    /// The number of input rows before pagination.
    pub total: usize,
}

/// Ranks all input records and selects the requested zero-based page.
///
/// Calls `rank` once per element in iterator order, then sorts by descending
/// rank, retaining iterator order for ties. The iterator must be finite and
/// rank keys must obey `Ord`. Returns a clipped last page, or empty rows for
/// empty input or an out-of-range page index (including overflowing offsets).
/// The page size must be positive. The total counts every input element,
/// including duplicates and elements outside the requested page.
#[must_use]
pub fn ranked_page<'a, T: 'a, K: Ord>(
    items: impl IntoIterator<Item = &'a T>,
    mut rank: impl FnMut(&'a T) -> K,
    page_index: usize,
    page_size: NonZeroUsize,
) -> RankedPage<'a, T> {
    let ranked = {
        let mut ranked: Vec<_> = items.into_iter().map(|item| (rank(item), item)).collect();
        ranked.sort_by(|left, right| right.0.cmp(&left.0));
        ranked
    };
    let total = ranked.len();
    let range = page_range(total, page_index, page_size);
    let rows = ranked
        .into_iter()
        .skip(range.start)
        .take(range.len())
        .map(|(_, item)| item)
        .collect();
    RankedPage { rows, total }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ranks_by_score_and_keeps_input_order_for_ties() {
        let items = [("a", 4), ("b", 9), ("c", 4), ("d", 0), ("e", 2)];
        let input = [&items[2], &items[1], &items[0], &items[3], &items[4]];
        let size = NonZeroUsize::new(2).expect("positive fixture size");
        let mut visited = Vec::new();
        let first = ranked_page(
            input,
            |item| {
                visited.push(item);
                item.1
            },
            0,
            size,
        );
        assert_eq!(visited, input);
        assert_eq!(first.total, 5);
        assert_eq!(first.rows, [&items[1], &items[2]]);
        assert!(std::ptr::eq(first.rows[1], std::ptr::from_ref(&items[2])));
    }

    #[test]
    fn returns_later_partial_and_unbounded_pages() {
        let items = [("a", 4), ("b", 9), ("c", 4), ("d", 0), ("e", 2)];
        let input = [&items[2], &items[1], &items[0], &items[3], &items[4]];
        let size = NonZeroUsize::new(2).expect("positive fixture size");
        let page = |index, size| ranked_page(input, |item| item.1, index, size);
        assert_eq!(page(1, size).rows, [&items[0], &items[4]]);
        assert_eq!(page(2, size).rows, [&items[3]]);
        assert_eq!(page(2, size).total, 5);
        assert_eq!(
            page(0, NonZeroUsize::MAX).rows,
            [&items[1], &items[2], &items[0], &items[4], &items[3]]
        );
    }

    #[test]
    fn out_of_range_pages_still_report_total_and_visit_each_item() {
        let items = [("a", 4), ("b", 9), ("c", 4), ("d", 0), ("e", 2)];
        let input = [&items[2], &items[1], &items[0], &items[3], &items[4]];
        let size = NonZeroUsize::new(2).expect("positive fixture size");
        for index in [3, usize::MAX] {
            let mut visited = Vec::new();
            let beyond = ranked_page(
                input,
                |item| {
                    visited.push(item);
                    item.1
                },
                index,
                size,
            );
            assert_eq!(visited, input);
            assert_eq!(beyond.total, 5);
            assert_eq!(beyond.rows, [] as [&(&str, i32); 0]);
        }
    }

    #[test]
    fn empty_input_has_no_rows_and_zero_total() {
        let size = NonZeroUsize::new(2).expect("positive fixture size");
        let empty = ranked_page(std::iter::empty::<&u8>(), |item| *item, 0, size);
        assert_eq!(empty.total, 0);
        assert_eq!(empty.rows, [] as [&u8; 0]);
        assert!(NonZeroUsize::new(0).is_none());
    }

    #[test]
    fn preserves_repeated_references_and_accepts_borrowed_rank_keys() {
        let size = NonZeroUsize::new(2).expect("positive fixture size");
        let names = [String::from("a"), String::from("b")];
        let repeated = ranked_page([&names[0], &names[1], &names[1]], String::as_str, 0, size);
        assert_eq!(repeated.total, 3);
        assert_eq!(repeated.rows, [&names[1], &names[1]]);
    }
}
