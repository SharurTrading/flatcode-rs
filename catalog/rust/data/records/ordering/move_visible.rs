//! Reorder a filtered list.

/// Direction in display order.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    /// Toward the start.
    Up,
    /// Toward the end.
    Down,
}
/// Move a selected row up or down past hidden records while keeping hidden slots fixed.
/// Select by physical index. Return the new index or None for a hidden, missing or immovable row.
#[must_use]
pub fn move_visible<T>(
    rows: &mut [T],
    index: usize,
    direction: Direction,
    visible: impl Fn(&T) -> bool,
) -> Option<usize> {
    if !visible(rows.get(index)?) {
        return None;
    }
    let next = match direction {
        Direction::Up => (0..index).rev().find(|&i| visible(&rows[i])),
        Direction::Down => (index.saturating_add(1)..rows.len()).find(|&i| visible(&rows[i])),
    }?;
    rows.swap(index, next);
    Some(next)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_round_trip_skips_hidden_slots_without_moving_them() {
        let mut rows = [1, 2, 4, 3, 5];
        let odd = |n: &i32| n % 2 == 1;
        assert_eq!(move_visible(&mut rows, 3, Direction::Up, odd), Some(0));
        assert_eq!(rows, [3, 2, 4, 1, 5]);
        assert_eq!(move_visible(&mut rows, 0, Direction::Down, odd), Some(3));
        assert_eq!(rows, [1, 2, 4, 3, 5]);
    }

    #[test]
    fn hidden_missing_and_boundary_selections_leave_order_unchanged() {
        let mut rows = [1, 2, 3];
        for index in [0, 1, usize::MAX] {
            assert_eq!(
                move_visible(&mut rows, index, Direction::Up, |n| *n != 2),
                None
            );
            assert_eq!(rows, [1, 2, 3]);
        }
    }
}
