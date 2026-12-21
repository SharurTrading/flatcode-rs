//! Compute twice the signed area of a closed polygon with integer coordinates.

/// Compute twice the signed area of a closed polygon with integer coordinates.
///
/// Closes the last vertex to the first; clockwise traversal produces negative signed area; self-intersection gives algebraic area.
// Each i32-coordinate determinant fits i64, and summing at most usize::MAX terms fits i128 on supported hosts.
#[allow(clippy::arithmetic_side_effects)]
#[must_use]
pub fn polygon_twice_signed_area(vertices: &[(i32, i32)]) -> i128 {
    vertices
        .iter()
        .zip(vertices.iter().cycle().skip(1))
        .map(|(&(ax, ay), &(bx, by))| {
            i128::from(ax) * i128::from(by) - i128::from(ay) * i128::from(bx)
        })
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn signed_area_tracks_traversal() {
        assert_eq!(
            [
                polygon_twice_signed_area(&[(0, 0), (3, 0), (3, 2), (0, 2)]),
                polygon_twice_signed_area(&[(0, 0), (0, 2), (3, 2), (3, 0)])
            ],
            [12, -12]
        );
    }

    #[test]
    fn closes_polygon_and_handles_degenerate_input() {
        assert_eq!(
            [
                polygon_twice_signed_area(&[(1, 1), (3, 1), (2, 3)]),
                polygon_twice_signed_area(&[(1, 1), (3, 1)])
            ],
            [4, 0]
        );
    }
}
