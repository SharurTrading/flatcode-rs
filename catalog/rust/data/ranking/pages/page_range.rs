//! Clipped ranges for zero-based slice pagination.

use std::{num::NonZeroUsize, ops::Range};

/// Returns the half-open slice range for the zero-based `page_index`.
///
/// Supply the slice length as `item_count`. The last page is clipped to the
/// length, and pages starting at or beyond the end return `item_count..item_count`.
/// The page size must be positive, as enforced by its type. The result is valid
/// even when calculating the requested page's offset would overflow `usize`.
#[must_use]
pub fn page_range(item_count: usize, page_index: usize, page_size: NonZeroUsize) -> Range<usize> {
    let start = page_index.saturating_mul(page_size.get()).min(item_count);
    let end = start.saturating_add(page_size.get()).min(item_count);
    start..end
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn returns_full_and_partial_pages_without_exceeding_length() {
        let items = ['a', 'b', 'c', 'd', 'e'];
        let size = NonZeroUsize::new(2).expect("positive fixture size");
        assert_eq!(items[page_range(items.len(), 0, size)], ['a', 'b']);
        assert_eq!(items[page_range(items.len(), 1, size)], ['c', 'd']);
        assert_eq!(items[page_range(items.len(), 2, size)], ['e']);
    }

    #[test]
    fn out_of_range_pages_are_empty_even_for_maximum_index() {
        let items = ['a', 'b', 'c', 'd', 'e'];
        let size = NonZeroUsize::new(2).expect("positive fixture size");
        assert_eq!(page_range(4, 2, size), 4..4);
        assert_eq!(page_range(5, 3, size), 5..5);
        assert_eq!(page_range(0, 0, size), 0..0);
        assert_eq!(page_range(items.len(), usize::MAX, size), 5..5);
    }

    #[test]
    fn handles_maximum_page_size_and_end_without_overflow() {
        let size = NonZeroUsize::new(2).expect("positive fixture size");
        let largest_size = NonZeroUsize::new(usize::MAX).expect("positive fixture size");
        assert_eq!(page_range(5, 0, largest_size), 0..5);
        assert_eq!(page_range(usize::MAX, 0, largest_size), 0..usize::MAX);
        let half = usize::MAX / 2;
        assert_eq!(
            page_range(usize::MAX, half, size),
            (usize::MAX - 1)..usize::MAX
        );
    }

    #[test]
    fn rejects_zero_page_size() {
        assert!(NonZeroUsize::new(0).is_none());
    }
}
