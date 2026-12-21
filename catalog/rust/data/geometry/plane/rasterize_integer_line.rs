//! Produce connected raster coordinates approximating a line segment with inclusive endpoints.

/// Produce connected raster coordinates approximating a line segment with inclusive endpoints.
///
/// Uses integer error accumulation; output point count is bounded by caller.
#[must_use]
pub fn rasterize_integer_line(
    start: (i32, i32),
    end: (i32, i32),
    max_points: usize,
) -> Option<Vec<(i32, i32)>> {
    let (mut x, mut y) = (i64::from(start.0), i64::from(start.1));
    let (x_end, y_end) = (i64::from(end.0), i64::from(end.1));
    let dx = i64::from(start.0.abs_diff(end.0));
    let vertical_distance = i64::from(start.1.abs_diff(end.1));
    let dy = vertical_distance.checked_neg()?;
    let count = usize::try_from(dx.max(vertical_distance).checked_add(1)?).ok()?;
    if count > max_points {
        return None;
    }
    let x_step = if x < x_end { 1 } else { -1 };
    let y_step = if y < y_end { 1 } else { -1 };
    let mut error = dx.checked_add(dy)?;
    let mut points = Vec::new();
    points.try_reserve_exact(count).ok()?;
    loop {
        points.push((i32::try_from(x).ok()?, i32::try_from(y).ok()?));
        if x == x_end && y == y_end {
            break;
        }
        let doubled = error.checked_mul(2)?;
        if doubled >= dy {
            error = error.checked_add(dy)?;
            x = x.checked_add(x_step)?;
        }
        if doubled <= dx {
            error = error.checked_add(dx)?;
            y = y.checked_add(y_step)?;
        }
    }
    Some(points)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn includes_endpoints_and_connected_steps() {
        assert_eq!(
            rasterize_integer_line((0, 0), (4, 2), 5),
            Some(vec![(0, 0), (1, 1), (2, 1), (3, 2), (4, 2)])
        );
    }

    #[test]
    fn rejects_line_above_point_budget() {
        assert_eq!(rasterize_integer_line((0, 0), (4, 2), 4), None);
    }

    #[test]
    fn handles_single_point_and_reverse_direction() {
        assert_eq!(
            [
                rasterize_integer_line((2, 2), (2, 2), 1),
                rasterize_integer_line((2, 2), (0, 0), 3)
            ],
            [Some(vec![(2, 2)]), Some(vec![(2, 2), (1, 1), (0, 0)])]
        );
    }
}
