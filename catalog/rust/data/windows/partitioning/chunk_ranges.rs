//! Half-open ranges partitioning a sequence into consecutive chunks.
//!
//! For five items and a chunk size of two, the ranges are `0..2`, `2..4`
//! and `4..5`.

use std::{num::NonZeroUsize, ops::Range};

/// Lazily yields adjacent, disjoint index ranges covering `0..item_count`.
///
/// Each range contains exactly `chunk_size` items except a possibly shorter
/// final range. Empty input yields no ranges. The chunk size must be positive,
/// as enforced by its type. All `usize` item counts and positive sizes are
/// supported without overflowing an index.
pub fn chunk_ranges(
    item_count: usize,
    chunk_size: NonZeroUsize,
) -> impl Iterator<Item = Range<usize>> {
    let size = chunk_size.get();
    (0..item_count)
        .step_by(size)
        .map(move |start| start..start.saturating_add(size).min(item_count))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn partitions_into_full_chunks_and_partial_tail() {
        let size = NonZeroUsize::new(2).expect("positive fixture size");
        assert_eq!(
            chunk_ranges(5, size).collect::<Vec<_>>(),
            [0..2, 2..4, 4..5]
        );
        assert_eq!(chunk_ranges(4, size).collect::<Vec<_>>(), [0..2, 2..4]);
        assert_eq!(
            chunk_ranges(3, NonZeroUsize::MIN).collect::<Vec<_>>(),
            [0..1, 1..2, 2..3]
        );
        assert_eq!(chunk_ranges(1, size).next(), Some(0..1));
        assert_eq!(chunk_ranges(0, size).next(), None);
    }

    #[test]
    fn handles_maximum_lengths_and_chunk_sizes_without_overflow() {
        let size = NonZeroUsize::new(2).expect("positive fixture size");
        let largest_size = NonZeroUsize::MAX;
        assert_eq!(chunk_ranges(2, largest_size).next(), Some(0..2));
        let mut ranges = chunk_ranges(usize::MAX, largest_size);
        assert_eq!(ranges.next(), Some(0..usize::MAX));
        assert_eq!(ranges.next(), None);
        let nearly_largest = NonZeroUsize::new(usize::MAX - 1).expect("positive fixture size");
        let mut ranges = chunk_ranges(usize::MAX, nearly_largest);
        assert_eq!(ranges.next(), Some(0..(usize::MAX - 1)));
        assert_eq!(ranges.next(), Some((usize::MAX - 1)..usize::MAX));
        assert_eq!(ranges.next(), None);
        assert_eq!(
            chunk_ranges(usize::MAX, size).take(2).collect::<Vec<_>>(),
            [0..2, 2..4]
        );
    }

    #[test]
    fn rejects_zero_chunk_size() {
        assert!(NonZeroUsize::new(0).is_none());
    }
}
