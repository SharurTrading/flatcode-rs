//! Map a contiguous read request onto local positions within ordered file segments.

/// Map a contiguous read request onto local positions within ordered file segments.
///
/// Chunk ranges must be non-overlapping, ascending and non-inverted; gaps are allowed.
#[must_use]
pub fn intersect_file_spans(
    request: std::ops::Range<u64>,
    chunks: &[std::ops::Range<u64>],
) -> Option<Vec<(usize, std::ops::Range<u64>)>> {
    if request.start > request.end {
        return None;
    }
    let mut prior = 0;
    let mut output = Vec::new();
    for (index, range) in chunks.iter().enumerate() {
        if range.start < prior || range.end < range.start {
            return None;
        }
        let start = request.start.max(range.start);
        let end = request.end.min(range.end);
        if start < end {
            output.push((
                index,
                start.checked_sub(range.start)?..end.checked_sub(range.start)?,
            ));
        }
        prior = range.end;
    }
    Some(output)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn maps_partial_intersections_into_segment_coordinates() {
        assert_eq!(
            intersect_file_spans(5..15, &[0..8, 8..12, 14..20]),
            Some(vec![(0, 5..8), (1, 0..4), (2, 0..1)])
        );
    }

    #[test]
    fn rejects_invalid_segment_order() {
        assert_eq!(intersect_file_spans(0..3, &[0..2, 1..3]), None);
    }
}
