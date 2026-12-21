//! Map an integer grid coordinate into a toroidal grid.

/// Map an integer grid coordinate into a toroidal grid.
///
/// Dimensions are positive; negative coordinates wrap around instead of clamping.
#[must_use]
pub fn wrap_grid_point(
    position: (i64, i64),
    rows: std::num::NonZeroU32,
    columns: std::num::NonZeroU32,
) -> (i64, i64) {
    let row = position.0.rem_euclid(i64::from(rows.get()));
    let column = position.1.rem_euclid(i64::from(columns.get()));
    (row, column)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wraps_negative_coordinates() {
        assert_eq!(
            wrap_grid_point(
                (-1, -7),
                std::num::NonZeroU32::new(3).expect("positive"),
                std::num::NonZeroU32::new(5).expect("positive")
            ),
            (2, 3)
        );
    }

    #[test]
    fn wraps_positive_coordinates() {
        assert_eq!(
            wrap_grid_point(
                (5, 7),
                std::num::NonZeroU32::new(3).expect("positive"),
                std::num::NonZeroU32::new(5).expect("positive")
            ),
            (2, 2)
        );
    }
}
