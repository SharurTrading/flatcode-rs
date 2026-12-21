//! Determine whether an integer point lies on a closed line segment.

/// Determine whether an integer point lies on a closed line segment.
///
/// Segment endpoints are inclusive; a zero-length segment matches only its endpoint.
#[must_use]
pub fn point_on_segment(point: (i32, i32), first: (i32, i32), last: (i32, i32)) -> bool {
    crate::orientation_2d::orientation_2d(first, last, point).is_eq()
        && (first.0.min(last.0)..=first.0.max(last.0)).contains(&point.0)
        && (first.1.min(last.1)..=first.1.max(last.1)).contains(&point.1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_collinear_point_inside_segment() {
        assert_eq!(
            [
                point_on_segment((1, 1), (0, 0), (4, 4)),
                point_on_segment((4, 4), (0, 0), (4, 4))
            ],
            [true, true]
        );
    }

    #[test]
    fn rejects_extension_and_off_line_points() {
        assert_eq!(
            [
                point_on_segment((5, 5), (0, 0), (4, 4)),
                point_on_segment((2, 3), (0, 0), (4, 4))
            ],
            [false, false]
        );
    }

    #[test]
    fn a_zero_length_segment_contains_only_its_endpoint() {
        let end = (i32::MIN, i32::MAX);
        assert!(point_on_segment(end, end, end));
        assert!(!point_on_segment((0, 0), end, end));
    }
}
