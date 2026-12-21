//! Find the smallest contiguous row-index span enclosing rows intersecting a half-open vertical viewport.

/// Find the smallest contiguous row-index span enclosing rows intersecting a half-open vertical viewport.
///
/// Offsets must start at zero, be sorted and include a final sentinel; zero-height rows may occur inside the returned span.
#[must_use]
pub fn visible_row_range(
    offsets: &[u128],
    viewport: std::ops::Range<u128>,
) -> Option<std::ops::Range<usize>> {
    if offsets.first() != Some(&0) || !offsets.is_sorted() || viewport.start > viewport.end {
        return None;
    }
    let total = *offsets.last()?;
    let start = viewport.start.min(total);
    let end = viewport.end.min(total);
    let row_count = offsets.len().checked_sub(1)?;
    if start == end {
        let index = offsets
            .partition_point(|&value| value <= start)
            .saturating_sub(1)
            .min(row_count);
        return Some(index..index);
    }
    let first = offsets
        .partition_point(|&value| value <= start)
        .checked_sub(1)?;
    let last = offsets.partition_point(|&value| value < end).min(row_count);
    Some(first..last)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selects_rows_crossing_viewport_edges() {
        assert_eq!(visible_row_range(&[0, 3, 7, 10, 15], 5..12), Some(1..4));
    }

    #[test]
    fn handles_viewport_past_content() {
        assert_eq!(visible_row_range(&[0, 3, 7], 8..12), Some(2..2));
    }

    #[test]
    fn skips_empty_rows_on_both_edges_of_a_viewport() {
        let offsets = [0, 0, 4, 4, 6, 6];
        assert_eq!(visible_row_range(&offsets, 0..4), Some(1..2));
        assert_eq!(visible_row_range(&offsets, 4..6), Some(3..4));
        assert_eq!(visible_row_range(&offsets, 3..5), Some(1..4));
    }
}
