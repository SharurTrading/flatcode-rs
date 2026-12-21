//! Construct the extreme-vertex convex hull of integer plane points using monotone chains.

/// Construct the extreme-vertex convex hull of integer plane points using monotone chains.
///
/// Duplicate and interior collinear points are omitted; result begins at the lexicographically smallest point and travels counterclockwise.
#[must_use]
pub fn convex_hull_vertices(points: &[(i32, i32)]) -> Vec<(i32, i32)> {
    use crate::orientation_2d::orientation_2d;
    fn chain(points: impl Iterator<Item = (i32, i32)>) -> Vec<(i32, i32)> {
        let mut hull = Vec::new();
        for point in points {
            while let [.., before, last] = hull.as_slice() {
                if orientation_2d(*before, *last, point).is_gt() {
                    break;
                }
                hull.pop();
            }
            hull.push(point);
        }
        hull
    }
    let mut ordered = points.to_vec();
    ordered.sort_unstable();
    ordered.dedup();
    if ordered.len() < 3 {
        return ordered;
    }
    let mut lower = chain(ordered.iter().copied());
    let mut upper = chain(ordered.iter().rev().copied());
    lower.pop();
    upper.pop();
    lower.extend(upper);
    lower
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn drops_interior_and_collinear_points() {
        assert_eq!(
            convex_hull_vertices(&[(1, 1), (0, 0), (2, 0), (2, 2), (0, 2), (1, 0), (0, 0)]),
            vec![(0, 0), (2, 0), (2, 2), (0, 2)]
        );
    }

    #[test]
    fn returns_two_extreme_points_for_collinear_set() {
        assert_eq!(
            convex_hull_vertices(&[(3, 3), (1, 1), (2, 2)]),
            vec![(1, 1), (3, 3)]
        );
    }
}
