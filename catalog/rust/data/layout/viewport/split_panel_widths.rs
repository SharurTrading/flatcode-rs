//! Resolve two panel widths while constraining a draggable divider to both panel minima.

/// Resolve two panel widths while constraining a draggable divider to both panel minima.
///
/// Panel widths exclude divider; returns None if minima cannot fit.
#[must_use]
pub fn split_panel_widths(
    total: u32,
    divider: u32,
    preferred_left: u32,
    min_left: u32,
    min_right: u32,
) -> Option<(u32, u32)> {
    let usable = total.checked_sub(divider)?;
    let max_left = usable.checked_sub(min_right)?;
    if min_left > max_left {
        return None;
    }
    let left = preferred_left.clamp(min_left, max_left);
    Some((left, usable.checked_sub(left)?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clamps_to_left_and_right_minima() {
        assert_eq!(
            [
                split_panel_widths(100, 2, 3, 20, 30),
                split_panel_widths(100, 2, 90, 20, 30)
            ],
            [Some((20, 78)), Some((68, 30))]
        );
    }

    #[test]
    fn rejects_impossible_layout() {
        assert_eq!(split_panel_widths(40, 4, 20, 20, 20), None);
    }
}
