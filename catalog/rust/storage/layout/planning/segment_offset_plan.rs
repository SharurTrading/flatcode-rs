//! Plan byte ranges for consecutive aligned segments, leaving required padding between segments.

/// Plan byte ranges for consecutive aligned segments, leaving required padding between segments.
///
/// Each segment begins at a multiple of alignment; zero-length segments are allowed; overflow is rejected.
// Remainder divisor is nonzero and every offset addition is checked.
#[allow(clippy::arithmetic_side_effects)]
#[must_use]
pub fn segment_offset_plan(
    lengths: &[u64],
    alignment: std::num::NonZeroU64,
) -> Option<Vec<std::ops::Range<u64>>> {
    let alignment = alignment.get();
    let mut cursor = 0_u64;
    let mut ranges = Vec::with_capacity(lengths.len());
    for &length in lengths {
        let remainder = cursor % alignment;
        if remainder != 0 {
            cursor = cursor.checked_add(alignment.checked_sub(remainder)?)?;
        }
        let end = cursor.checked_add(length)?;
        ranges.push(cursor..end);
        cursor = end;
    }
    Some(ranges)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inserts_padding_between_segments() {
        assert_eq!(
            segment_offset_plan(&[3, 2, 8], std::num::NonZeroU64::new(4).expect("positive")),
            Some(vec![0..3, 4..6, 8..16])
        );
    }

    #[test]
    fn rejects_alignment_or_payload_overflow() {
        assert_eq!(
            segment_offset_plan(
                &[u64::MAX, 1],
                std::num::NonZeroU64::new(2).expect("positive")
            ),
            None
        );
    }
}
