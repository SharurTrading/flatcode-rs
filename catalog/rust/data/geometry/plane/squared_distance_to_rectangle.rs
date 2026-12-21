//! Calculate exact squared Euclidean distance from an integer point to an axis-aligned closed rectangle.

/// Calculate exact squared Euclidean distance from an integer point to an axis-aligned closed rectangle.
///
/// Rectangle bounds are inclusive and may be degenerate; inverted bounds are invalid.
#[must_use]
pub fn squared_distance_to_rectangle(
    point: (i32, i32),
    rectangle: (i32, i32, i32, i32),
) -> Option<u128> {
    let (left, top, right, bottom) = rectangle;
    if left > right || top > bottom {
        return None;
    }
    let nearest_x = point.0.clamp(left, right);
    let nearest_y = point.1.clamp(top, bottom);
    u128::from(point.0.abs_diff(nearest_x))
        .pow(2)
        .checked_add(u128::from(point.1.abs_diff(nearest_y)).pow(2))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn returns_zero_for_inside_or_boundary_points() {
        assert_eq!(
            [
                squared_distance_to_rectangle((1, 1), (0, 0, 2, 2)),
                squared_distance_to_rectangle((2, 2), (0, 0, 2, 2))
            ],
            [Some(0), Some(0)]
        );
    }

    #[test]
    fn computes_distance_to_nearest_corner() {
        assert_eq!(
            squared_distance_to_rectangle((5, 6), (0, 0, 2, 2)),
            Some(25)
        );
    }
}
