//! Reorder selected row groups.

use crate::move_visible::Direction;
/// Move each contiguous run of selected records one slot toward the requested edge.
/// Preserve selection order and unselected order. Runs already against the requested edge stay put. Return the number of moved rows.
pub fn move_selected<T>(
    rows: &mut [T],
    direction: Direction,
    selected: impl Fn(&T) -> bool,
) -> usize {
    let mut moved = 0;
    let mut gap = None;
    for step in 0..rows.len() {
        let index = match direction {
            Direction::Up => step,
            Direction::Down => rows.len().saturating_sub(step).saturating_sub(1),
        };
        if selected(&rows[index]) {
            if let Some(empty) = gap {
                rows.swap(empty, index);
                moved = usize::saturating_add(moved, 1);
                gap = Some(index);
            }
        } else {
            gap = Some(index);
        }
    }
    moved
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn moves_each_run_one_slot_except_the_run_already_at_the_top() {
        let mut rows = [1, 2, 3, 5, 4, 6, 7];
        assert_eq!(move_selected(&mut rows, Direction::Up, |r| r % 2 == 1), 3);
        assert_eq!(rows, [1, 3, 5, 2, 4, 7, 6]);
    }

    #[test]
    fn moving_down_preserves_the_order_within_the_selected_run() {
        let mut rows = [1, 3, 2, 5];
        assert_eq!(move_selected(&mut rows, Direction::Down, |r| r % 2 == 1), 2);
        assert_eq!(rows, [2, 1, 3, 5]);
    }
}
