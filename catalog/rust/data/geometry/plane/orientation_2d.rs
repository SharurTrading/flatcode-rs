//! Determine the orientation of three integer plane points using a widened determinant.

/// Determine the orientation of three integer plane points using a widened determinant.
///
/// Greater means counterclockwise, Less clockwise, Equal collinear.
// Differences of i32 coordinates and their determinant fit i128.
#[allow(clippy::arithmetic_side_effects)]
#[must_use]
pub fn orientation_2d(a: (i32, i32), b: (i32, i32), c: (i32, i32)) -> std::cmp::Ordering {
    let ab = (
        i128::from(b.0) - i128::from(a.0),
        i128::from(b.1) - i128::from(a.1),
    );
    let ac = (
        i128::from(c.0) - i128::from(a.0),
        i128::from(c.1) - i128::from(a.1),
    );
    (ab.0 * ac.1 - ab.1 * ac.0).cmp(&0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn classifies_orientation() {
        assert_eq!(
            [
                orientation_2d((0, 0), (2, 0), (0, 3)),
                orientation_2d((0, 0), (0, 3), (2, 0)),
                orientation_2d((0, 0), (1, 1), (2, 2))
            ],
            [
                std::cmp::Ordering::Greater,
                std::cmp::Ordering::Less,
                std::cmp::Ordering::Equal
            ]
        );
    }

    #[test]
    fn handles_wide_determinant() {
        assert_eq!(
            orientation_2d(
                (i32::MIN, i32::MIN),
                (i32::MAX, i32::MIN),
                (i32::MAX, i32::MAX)
            ),
            std::cmp::Ordering::Greater
        );
    }
}
