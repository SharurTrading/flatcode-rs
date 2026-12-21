//! Find the tightest axis-aligned coordinate bounds containing every point.

/// Find the tightest axis-aligned coordinate bounds containing every point.
///
/// Returns `(min_x, min_y, max_x, max_y)` with inclusive endpoints.
#[must_use]
pub fn point_bounding_box(points: &[(i32, i32)]) -> Option<(i32, i32, i32, i32)> {
    let &(first_x, first_y) = points.first()?;
    Some(points.iter().fold(
        (first_x, first_y, first_x, first_y),
        |(min_x, min_y, max_x, max_y), &(x, y)| {
            (min_x.min(x), min_y.min(y), max_x.max(x), max_y.max(y))
        },
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn includes_points_on_independent_axes() {
        assert_eq!(
            point_bounding_box(&[(2, -5), (7, 1), (0, 3)]),
            Some((0, -5, 7, 3))
        );
    }

    #[test]
    fn distinguishes_empty_point_set() {
        assert_eq!(point_bounding_box(&[]), None);
    }
}
