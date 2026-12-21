//! Determine whether two closed line segments have any point in common.

/// Determine whether two closed line segments have any point in common.
///
/// Exact integer coordinates; endpoint touching and collinear overlap count as intersection.
#[must_use]
pub fn line_segments_intersect(a: (i32, i32), b: (i32, i32), c: (i32, i32), d: (i32, i32)) -> bool {
    use crate::{orientation_2d::orientation_2d, point_on_segment::point_on_segment};
    let ab_c = orientation_2d(a, b, c);
    let ab_d = orientation_2d(a, b, d);
    let cd_a = orientation_2d(c, d, a);
    let cd_b = orientation_2d(c, d, b);
    if !ab_c.is_eq() && !ab_d.is_eq() && !cd_a.is_eq() && !cd_b.is_eq() {
        return ab_c != ab_d && cd_a != cd_b;
    }
    point_on_segment(a, c, d)
        || point_on_segment(b, c, d)
        || point_on_segment(c, a, b)
        || point_on_segment(d, a, b)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recognizes_crossing_touching_and_overlapping_segments() {
        assert_eq!(
            [
                line_segments_intersect((0, 0), (4, 4), (0, 4), (4, 0)),
                line_segments_intersect((0, 0), (2, 2), (2, 2), (3, 4)),
                line_segments_intersect((0, 0), (5, 0), (2, 0), (7, 0))
            ],
            [true, true, true]
        );
    }

    #[test]
    fn rejects_separated_collinear_segments() {
        assert!(!(line_segments_intersect((0, 0), (1, 0), (2, 0), (3, 0))));
    }
}
