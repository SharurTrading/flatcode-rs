//! Calculate the shared area of two axis-aligned half-open rectangles.

/// Calculate the shared area of two axis-aligned half-open rectangles.
///
/// Each rectangle is `(min_x, min_y, max_x, max_y)`; inverted bounds are invalid.
// Each rectangle dimension fits u32; the product fits u64.
#[allow(clippy::arithmetic_side_effects)]
#[must_use]
pub fn rect_intersection_area(
    left: (i32, i32, i32, i32),
    right: (i32, i32, i32, i32),
) -> Option<u64> {
    let (left_min_x, left_min_y, left_max_x, left_max_y) = left;
    let (right_min_x, right_min_y, right_max_x, right_max_y) = right;
    if left_min_x > left_max_x
        || left_min_y > left_max_y
        || right_min_x > right_max_x
        || right_min_y > right_max_y
    {
        return None;
    }
    let min_x = left_min_x.max(right_min_x);
    let max_x = left_max_x.min(right_max_x);
    let min_y = left_min_y.max(right_min_y);
    let max_y = left_max_y.min(right_max_y);
    if min_x >= max_x || min_y >= max_y {
        return Some(0);
    }
    Some(u64::from(min_x.abs_diff(max_x)) * u64::from(min_y.abs_diff(max_y)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn computes_partial_overlap() {
        assert_eq!(rect_intersection_area((0, 0, 5, 4), (3, 1, 9, 8)), Some(6));
    }

    #[test]
    fn handles_touching_and_malformed_rectangles() {
        assert_eq!(
            [
                rect_intersection_area((0, 0, 2, 2), (2, 0, 4, 2)),
                rect_intersection_area((2, 0, 1, 2), (0, 0, 4, 2))
            ],
            [Some(0), None]
        );
    }
}
