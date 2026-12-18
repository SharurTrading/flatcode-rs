//! Half-open ranges of consecutive, possibly overlapping, full windows.
//!
//! For five items and window size three, the ranges are `0..3`, `1..4`
//! and `2..5`.

use std::{num::NonZeroUsize, ops::Range};

/// Lazily yields every full window range of the requested positive size.
///
/// Starts advance by one item, beginning at zero. Every range contains exactly
/// `window_size` items and ends at or before `item_count`. When the size
/// exceeds the item count, including empty input, there are no windows.
/// All `usize` item counts and positive window sizes are supported.
pub fn sliding_ranges(
    item_count: usize,
    window_size: NonZeroUsize,
) -> impl Iterator<Item = Range<usize>> {
    let size = window_size.get();
    let start_count = item_count
        .checked_sub(size)
        .map_or(0, |last_start| last_start.saturating_add(1));
    (0..start_count).map(move |start| start..start.saturating_add(size))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn returns_overlapping_complete_windows_only() {
        let size = NonZeroUsize::new(3).expect("positive fixture size");
        assert_eq!(
            sliding_ranges(5, size).collect::<Vec<_>>(),
            [0..3, 1..4, 2..5]
        );
        let mut ranges = sliding_ranges(3, size);
        assert_eq!(ranges.next(), Some(0..3));
        assert_eq!(ranges.next(), None);
        assert_eq!(sliding_ranges(2, size).next(), None);
        assert_eq!(sliding_ranges(0, size).next(), None);
        assert_eq!(
            sliding_ranges(3, NonZeroUsize::MIN).collect::<Vec<_>>(),
            [0..1, 1..2, 2..3]
        );
    }

    #[test]
    fn handles_maximum_lengths_and_window_sizes_without_overflow() {
        let mut ranges = sliding_ranges(usize::MAX, NonZeroUsize::MAX);
        assert_eq!(ranges.next(), Some(0..usize::MAX));
        assert_eq!(ranges.next(), None);
        let nearly_largest = NonZeroUsize::new(usize::MAX - 1).expect("positive fixture size");
        let mut ranges = sliding_ranges(usize::MAX, nearly_largest);
        assert_eq!(ranges.next(), Some(0..(usize::MAX - 1)));
        assert_eq!(ranges.next(), Some(1..usize::MAX));
        assert_eq!(ranges.next(), None);
        assert_eq!(
            sliding_ranges(usize::MAX, NonZeroUsize::MIN)
                .take(2)
                .collect::<Vec<_>>(),
            [0..1, 1..2]
        );
    }

    #[test]
    fn rejects_zero_window_size() {
        assert!(NonZeroUsize::new(0).is_none());
    }
}
