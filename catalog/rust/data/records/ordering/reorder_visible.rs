//! Filtered drag and drop.

/// Insert a visible row at another visible position, shifting only visible slots.
/// Both indices refer to the original physical slice. Reject missing or hidden endpoints without mutation.
#[must_use]
pub fn reorder_visible<T>(
    rows: &mut [T],
    source: usize,
    target: usize,
    visible: impl Fn(&T) -> bool,
) -> bool {
    if !rows.get(source).is_some_and(&visible) || !rows.get(target).is_some_and(&visible) {
        return false;
    }
    let mut cursor = source;
    let mut previous = source;
    while cursor != target {
        let next = if source < target {
            cursor.saturating_add(1)
        } else {
            cursor.saturating_sub(1)
        };
        if visible(&rows[next]) {
            rows.swap(previous, next);
            previous = next;
        }
        cursor = next;
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inserts_a_row_without_displacing_hidden_rows() {
        let mut rows = [1, 0, 2, 0, 3];
        assert!(reorder_visible(&mut rows, 0, 4, |n| *n != 0));
        assert_eq!(rows, [2, 0, 3, 0, 1]);
        assert!(reorder_visible(&mut rows, 4, 0, |n| *n != 0));
        assert_eq!(rows, [1, 0, 2, 0, 3]);
    }

    #[test]
    fn invalid_endpoints_never_move_rows() {
        let mut rows = [1, 2];
        assert!(!reorder_visible(&mut rows, 1, 0, |n| *n > 1));
        assert!(!reorder_visible(&mut rows, 0, 2, |_| true));
        assert_eq!(rows, [1, 2]);
    }
}
