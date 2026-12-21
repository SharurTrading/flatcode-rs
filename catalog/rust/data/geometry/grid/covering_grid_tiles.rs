//! Find half-open grid tile index ranges that cover a nonempty axis-aligned rectangle.

/// Find half-open grid tile index ranges that cover a nonempty axis-aligned rectangle.
///
/// Coordinates are integer units, tile size positive, grid origin zero; inverted or empty rectangles have no tile coverage.
#[must_use]
pub fn covering_grid_tiles(
    area: (i32, i32, i32, i32),
    tile: std::num::NonZeroU32,
) -> Option<(std::ops::Range<i64>, std::ops::Range<i64>)> {
    let (left, top, right, bottom) = area;
    if left >= right || top >= bottom {
        return None;
    }
    let tile = i64::from(tile.get());
    let start_x = i64::from(left).div_euclid(tile);
    let end_x = i64::from(right)
        .checked_sub(1)?
        .div_euclid(tile)
        .checked_add(1)?;
    let start_y = i64::from(top).div_euclid(tile);
    let end_y = i64::from(bottom)
        .checked_sub(1)?
        .div_euclid(tile)
        .checked_add(1)?;
    Some((start_x..end_x, start_y..end_y))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn covers_negative_and_positive_coordinates() {
        assert_eq!(
            covering_grid_tiles(
                (-3, -5, 4, 1),
                std::num::NonZeroU32::new(4).expect("positive")
            ),
            Some((-1..1, -2..1))
        );
    }

    #[test]
    fn omits_tile_after_exact_boundary() {
        assert_eq!(
            covering_grid_tiles(
                (0, 0, 8, 4),
                std::num::NonZeroU32::new(4).expect("positive")
            ),
            Some((0..2, 0..1))
        );
    }
}
