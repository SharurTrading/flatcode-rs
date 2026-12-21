//! Find the point minimizing exact squared Euclidean distance.

/// Find the point minimizing exact squared Euclidean distance.
///
/// All coordinates use i32 units; equal distances choose the first original point.
#[must_use]
pub fn nearest_plane_point(query: (i32, i32), points: &[(i32, i32)]) -> Option<usize> {
    points
        .iter()
        .enumerate()
        .min_by_key(|(_, point)| {
            u128::from(query.0.abs_diff(point.0))
                .pow(2)
                .saturating_add(u128::from(query.1.abs_diff(point.1)).pow(2))
        })
        .map(|(index, _)| index)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uses_exact_squared_distance_and_stable_tie() {
        assert_eq!(
            nearest_plane_point((0, 0), &[(5, 5), (2, 0), (0, 2)]),
            Some(1)
        );
    }

    #[test]
    fn supports_wide_coordinate_differences() {
        assert_eq!(
            nearest_plane_point((i32::MIN, i32::MIN), &[(i32::MAX, i32::MAX), (0, 0)]),
            Some(1)
        );
    }
}
