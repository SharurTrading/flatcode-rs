//! Pagination over ranked current records.
//!
//! For versioned catalog rows, `current_ranked_page(&rows, |row| row.id,
//! |row| row.revision, |row| row.active, |row| row.score, 0, size)` selects the
//! highest-scoring active current records on the first page.

use crate::{
    current_records::current_records,
    ranked_page::{RankedPage, ranked_page},
};
use std::num::NonZeroUsize;

/// Selects current records, filters them, then returns a ranked page.
///
/// Calls `key` then `revision` once per input record, retaining the earliest
/// occurrence of the highest revision per key. Calls `keep` once per resolved
/// record in ascending key order, then `rank` once per retained record in that
/// order. Ranks are descending and equal ranks preserve ascending key order.
/// Keys, revisions and ranks must obey `Ord`. The total counts all retained
/// records before pagination. The positive page size and zero-based index select
/// a clipped page, or empty rows for an empty or out-of-range page, even when
/// its offset overflows. All result references borrow from the input slice.
#[must_use]
pub fn current_ranked_page<'a, T, K: Ord, R: Ord, S: Ord>(
    items: &'a [T],
    key: impl FnMut(&'a T) -> K,
    revision: impl FnMut(&'a T) -> R,
    keep: impl FnMut(&'a T) -> bool,
    rank: impl FnMut(&'a T) -> S,
    page_index: usize,
    page_size: NonZeroUsize,
) -> RankedPage<'a, T> {
    let records = current_records(items, key, revision, keep);
    ranked_page(records, rank, page_index, page_size)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn contract() {
        let items = [
            ("c", 4, true, 7),
            ("b", 1, true, 100),
            ("d", 0, true, 12),
            ("a", 4, true, 7),
            ("b", 2, false, 100),
            ("a", 4, true, 99),
            ("e", 5, false, 5),
            ("e", 5, true, 200),
            ("f", 2, true, 2),
            ("f", 1, true, 70),
        ];
        let size = NonZeroUsize::new(2).unwrap();
        let calls = RefCell::new(Vec::new());
        let first = current_ranked_page(
            &items,
            |item| {
                calls.borrow_mut().push(("key", item));
                item.0
            },
            |item| {
                calls.borrow_mut().push(("revision", item));
                item.1
            },
            |item| {
                calls.borrow_mut().push(("keep", item));
                item.2
            },
            |item| {
                calls.borrow_mut().push(("rank", item));
                item.3
            },
            0,
            size,
        );
        let expected_calls: Vec<_> = items
            .iter()
            .flat_map(|item| [("key", item), ("revision", item)])
            .chain([3, 4, 0, 2, 6, 8].map(|index| ("keep", &items[index])))
            .chain([3, 0, 2, 8].map(|index| ("rank", &items[index])))
            .collect();
        assert_eq!(*calls.borrow(), expected_calls);
        assert_eq!(first.total, 4);
        assert_eq!(first.rows, [&items[2], &items[3]]);
        assert!(std::ptr::eq(first.rows[1], std::ptr::from_ref(&items[3])));

        let page = |index, size| {
            current_ranked_page(
                &items,
                |item| item.0,
                |item| item.1,
                |item| item.2,
                |item| item.3,
                index,
                size,
            )
        };
        let second = page(1, size);
        assert_eq!(second.total, 4);
        assert_eq!(second.rows, [&items[0], &items[8]]);
        assert_eq!(page(1, NonZeroUsize::new(3).unwrap()).rows, [&items[8]]);
        assert_eq!(
            page(0, NonZeroUsize::MAX).rows,
            [&items[2], &items[3], &items[0], &items[8]]
        );
        for index in [2, usize::MAX] {
            let beyond = page(index, size);
            assert_eq!(beyond.total, 4);
            assert_eq!(beyond.rows, [] as [&(&str, i32, bool, i32); 0]);
        }

        let empty = current_ranked_page(
            &items[..0],
            |item| item.0,
            |item| item.1,
            |item| item.2,
            |item| item.3,
            0,
            size,
        );
        assert_eq!(empty.total, 0);
        assert_eq!(empty.rows, [] as [&(&str, i32, bool, i32); 0]);
        let excluded = current_ranked_page(
            &items,
            |item| item.0,
            |item| item.1,
            |_| false,
            |item| item.3,
            0,
            size,
        );
        assert_eq!(excluded, empty);
        assert!(NonZeroUsize::new(0).is_none());
    }
}
