//! Find one of a fixed number of nearly equal contiguous integer chunks without allocating the entire distribution.

/// Find one of a fixed number of nearly equal contiguous integer chunks without allocating the entire distribution.
///
/// Chunk indexes are zero-based; extra units go to earlier chunks.
// The checked index is below the part count; partition endpoints are bounded by total.
#[allow(clippy::arithmetic_side_effects)]
#[must_use]
pub fn split_equal_chunks(
    total: u64,
    parts: std::num::NonZeroUsize,
    index: usize,
) -> Option<std::ops::Range<u64>> {
    let parts = u64::try_from(parts.get()).ok()?;
    let index = u64::try_from(index).ok()?;
    if index >= parts {
        return None;
    }
    let size = total / parts;
    let excess = total % parts;
    let start = index * size + index.min(excess);
    let len = size + u64::from(index < excess);
    Some(start..start + len)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn partitions_without_gaps() {
        assert_eq!(
            [
                split_equal_chunks(10, std::num::NonZeroUsize::new(3).expect("positive"), 0),
                split_equal_chunks(10, std::num::NonZeroUsize::new(3).expect("positive"), 1),
                split_equal_chunks(10, std::num::NonZeroUsize::new(3).expect("positive"), 2)
            ],
            [Some(0..4), Some(4..7), Some(7..10)]
        );
    }

    #[test]
    fn handles_empty_part_and_invalid_index() {
        assert_eq!(
            [
                split_equal_chunks(0, std::num::NonZeroUsize::MIN, 0),
                split_equal_chunks(0, std::num::NonZeroUsize::MIN, 1)
            ],
            [Some(0..0), None]
        );
    }
}
