//! Compute the smallest viewport start that reveals an item without exceeding content bounds.

/// Compute the smallest viewport start that reveals an item without exceeding content bounds.
///
/// Both intervals are half-open and within content; items larger than the viewport are aligned at their beginning.
#[must_use]
pub fn scroll_to_reveal(
    viewport: std::ops::Range<u64>,
    item: std::ops::Range<u64>,
    content_length: u64,
) -> Option<u64> {
    if viewport.start > viewport.end
        || item.start > item.end
        || viewport.end > content_length
        || item.end > content_length
    {
        return None;
    }
    let length = viewport.end.checked_sub(viewport.start)?;
    let item_length = item.end.checked_sub(item.start)?;
    let max_start = content_length.checked_sub(length)?;
    let start = if item_length > length || item.start < viewport.start {
        item.start
    } else if item.end > viewport.end {
        item.end.checked_sub(length)?
    } else {
        viewport.start
    };
    Some(start.min(max_start))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn moves_only_enough_to_reveal_item() {
        assert_eq!(scroll_to_reveal(10..20, 18..23, 100), Some(13));
    }

    #[test]
    fn keeps_visible_item_stationary() {
        assert_eq!(scroll_to_reveal(10..20, 12..15, 100), Some(10));
    }

    #[test]
    fn rejects_invalid_bounds() {
        assert_eq!(scroll_to_reveal(0..10, 8..12, 10), None);
    }
}
