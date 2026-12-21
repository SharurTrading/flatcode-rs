//! Calculate the byte span for a fixed-size part of a file.

/// Calculate the byte span for a fixed-size part of a file.
///
/// Part index is zero-based; the final part can be shorter; a part starting at EOF is absent.
#[must_use]
pub fn file_part_span(
    total_bytes: u64,
    part_bytes: std::num::NonZeroU64,
    part_index: u64,
) -> Option<std::ops::Range<u64>> {
    let start = part_bytes.get().checked_mul(part_index)?;
    if start >= total_bytes {
        return None;
    }
    let end = start.saturating_add(part_bytes.get()).min(total_bytes);
    Some(start..end)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clips_final_part_to_file_end() {
        assert_eq!(
            file_part_span(17, std::num::NonZeroU64::new(8).expect("positive"), 2),
            Some(16..17)
        );
    }

    #[test]
    fn rejects_start_at_end_and_overflow() {
        assert_eq!(
            [
                file_part_span(16, std::num::NonZeroU64::new(8).expect("positive"), 2),
                file_part_span(u64::MAX, std::num::NonZeroU64::MAX, 2)
            ],
            [None, None]
        );
    }
}
