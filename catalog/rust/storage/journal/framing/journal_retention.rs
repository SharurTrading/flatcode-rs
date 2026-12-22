//! Select journal segments that a checkpoint makes deletable.

/// Return ids of segments that may be deleted, oldest first.
///
/// `segments` must be ordered oldest to newest, each with the last
/// sequence it contains. A segment is deletable when its last sequence
/// is at or below `checkpoint_sequence`, but the newest
/// `keep_newest_segments` segments overall are always retained, and the
/// final (active) segment is never deleted even when
/// `keep_newest_segments` is zero.
#[must_use]
pub fn deletable_segments<I: Copy>(
    segments: &[(I, u64)],
    checkpoint_sequence: u64,
    keep_newest_segments: usize,
) -> Vec<I> {
    let retain = keep_newest_segments.max(1);
    let deletable_prefix = segments.len().saturating_sub(retain);
    segments[..deletable_prefix]
        .iter()
        .filter_map(|&(id, last_sequence)| (last_sequence <= checkpoint_sequence).then_some(id))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_input_deletes_nothing() {
        let segments: [(u32, u64); 0] = [];
        assert_eq!(deletable_segments(&segments, 100, 0), Vec::<u32>::new());
        assert_eq!(deletable_segments(&segments, 100, 3), Vec::<u32>::new());
    }

    #[test]
    fn deletes_segments_at_or_below_checkpoint_oldest_first() {
        let segments = [(1_u32, 10_u64), (2, 20), (3, 30), (4, 40)];
        assert_eq!(deletable_segments(&segments, 30, 0), [1, 2, 3]);
    }

    #[test]
    fn checkpoint_boundary_is_inclusive_and_below_deletes_none() {
        let segments = [(1_u32, 10_u64), (2, 20), (3, 30)];
        assert_eq!(deletable_segments(&segments, 20, 0), [1, 2]);
        assert_eq!(deletable_segments(&segments, 9, 0), Vec::<u32>::new());
    }

    #[test]
    fn newest_segments_are_retained_even_below_checkpoint() {
        let segments = [(1_u32, 10_u64), (2, 20), (3, 30), (4, 40)];
        assert_eq!(deletable_segments(&segments, 40, 2), [1, 2]);
        assert_eq!(deletable_segments(&segments, 40, 4), Vec::<u32>::new());
    }

    #[test]
    fn final_active_segment_survives_keep_zero() {
        let segments = [(1_u32, 10_u64), (2, 20)];
        assert_eq!(deletable_segments(&segments, u64::MAX, 0), [1]);
        let single = [(7_u32, 5_u64)];
        assert_eq!(deletable_segments(&single, u64::MAX, 0), Vec::<u32>::new());
    }

    #[test]
    fn keep_larger_than_segment_count_retains_everything() {
        let segments = [(1_u32, 10_u64), (2, 20)];
        assert_eq!(
            deletable_segments(&segments, u64::MAX, usize::MAX),
            Vec::<u32>::new()
        );
    }

    #[test]
    fn works_with_non_numeric_copy_ids() {
        let segments = [("a", 1_u64), ("b", 2), ("c", 3)];
        assert_eq!(deletable_segments(&segments, 2, 1), ["a", "b"]);
    }
}
