//! Classify an integer point against a polygon using exact edge and winding tests.

use crate::{orientation_2d::orientation_2d, point_on_segment::point_on_segment};

/// Relationship of a point to a polygon.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PolygonRelation {
    /// Point lies outside.
    Outside,
    /// Point lies strictly inside.
    Inside,
    /// Point lies on a closed edge.
    Boundary,
}

/// Classify a point against a simple polygon.
#[must_use]
pub fn point_polygon_relation(
    point: (i32, i32),
    vertices: &[(i32, i32)],
) -> Option<PolygonRelation> {
    if vertices.len() < 3 {
        return None;
    }
    let mut winding = 0_i128;
    for (&a, &b) in vertices.iter().zip(vertices.iter().cycle().skip(1)) {
        if point_on_segment(point, a, b) {
            return Some(PolygonRelation::Boundary);
        }
        let orientation = orientation_2d(a, b, point);
        if a.1 <= point.1 && point.1 < b.1 && orientation.is_gt() {
            winding = winding.checked_add(1)?;
        } else if b.1 <= point.1 && point.1 < a.1 && orientation.is_lt() {
            winding = winding.checked_sub(1)?;
        }
    }
    Some(if winding == 0 {
        PolygonRelation::Outside
    } else {
        PolygonRelation::Inside
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn distinguishes_inside_outside_and_edge() {
        let square = [(0, 0), (4, 0), (4, 4), (0, 4)];
        assert_eq!(
            point_polygon_relation((2, 2), &square),
            Some(PolygonRelation::Inside)
        );
        assert_eq!(
            point_polygon_relation((5, 2), &square),
            Some(PolygonRelation::Outside)
        );
        assert_eq!(
            point_polygon_relation((4, 2), &square),
            Some(PolygonRelation::Boundary)
        );
    }

    #[test]
    fn handles_concave_polygon() {
        let polygon = [(0, 0), (4, 0), (4, 1), (1, 1), (1, 4), (0, 4)];
        assert_eq!(
            point_polygon_relation((2, 2), &polygon),
            Some(PolygonRelation::Outside)
        );
    }
}
