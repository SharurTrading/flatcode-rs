//! Compute exact area covered by the union of axis-aligned half-open rectangles.

/// Compute exact area covered by the union of axis-aligned half-open rectangles.
///
/// Rectangles may overlap but must have non-inverted bounds; coordinate grid cell count is bounded.
#[must_use]
pub fn rectangle_union_area(rectangles: &[(i32, i32, i32, i32)], max_cells: usize) -> Option<u128> {
    let mut xs = Vec::new();
    let mut ys = Vec::new();
    for &(left, top, right, bottom) in rectangles {
        if left > right || top > bottom {
            return None;
        }
        xs.extend([left, right]);
        ys.extend([top, bottom]);
    }
    xs.sort_unstable();
    xs.dedup();
    ys.sort_unstable();
    ys.dedup();
    if xs.len() < 2 || ys.len() < 2 {
        return Some(0);
    }
    if xs
        .len()
        .checked_sub(1)?
        .checked_mul(ys.len().checked_sub(1)?)?
        > max_cells
    {
        return None;
    }
    let mut area = 0_u128;
    for horizontal in xs.windows(2) {
        for vertical in ys.windows(2) {
            if rectangles.iter().any(|&(left, top, right, bottom)| {
                left <= horizontal[0]
                    && horizontal[1] <= right
                    && top <= vertical[0]
                    && vertical[1] <= bottom
            }) {
                let width = u128::from(horizontal[0].abs_diff(horizontal[1]));
                let height = u128::from(vertical[0].abs_diff(vertical[1]));
                area = area.checked_add(width.checked_mul(height)?)?;
            }
        }
    }
    Some(area)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_overlapping_rectangles_only_once() {
        assert_eq!(
            rectangle_union_area(&[(0, 0, 4, 4), (2, 2, 6, 5)], 9),
            Some(24)
        );
    }

    #[test]
    fn rejects_inverted_bounds_and_excessive_grid() {
        assert_eq!(
            [
                rectangle_union_area(&[(1, 0, 0, 2)], 1),
                rectangle_union_area(&[(0, 0, 4, 4), (2, 2, 6, 5)], 8)
            ],
            [None, None]
        );
    }

    #[test]
    fn matches_unit_cell_coverage_for_overlapping_rectangles() {
        let tiles = [(-1, -1, 1, 2), (0, 0, 2, 2), (-1, 0, 1, 2), (0, -1, 0, 1)];
        for mask in 0..16 {
            let selected: Vec<_> = tiles
                .iter()
                .enumerate()
                .filter(|(index, _)| mask & (1 << index) != 0)
                .map(|(_, tile)| *tile)
                .collect();
            let mut covered = std::collections::BTreeSet::new();
            for &(left, top, right, bottom) in &selected {
                for x in left..right {
                    for y in top..bottom {
                        covered.insert((x, y));
                    }
                }
            }
            assert_eq!(
                rectangle_union_area(&selected, 9),
                Some(covered.len() as u128)
            );
        }
    }
}
