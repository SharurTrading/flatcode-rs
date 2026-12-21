//! Map an anchored row index through one contiguous insertion, deletion or replacement.

/// Map an anchored row index through one contiguous insertion, deletion or replacement.
///
/// Anchor and edit ranges refer to the pre-edit list; an anchor inside deleted content chooses the first replacement or next surviving row, then the prior row if necessary.
#[must_use]
pub fn scroll_anchor_after_edit(
    anchor: usize,
    edit: std::ops::Range<usize>,
    inserted: usize,
    old_count: usize,
) -> Option<usize> {
    if anchor >= old_count || edit.start > edit.end || edit.end > old_count {
        return None;
    }
    let new_count = old_count.checked_sub(edit.len())?.checked_add(inserted)?;
    if new_count == 0 {
        return None;
    }
    let shifted = if anchor < edit.start {
        anchor
    } else if anchor >= edit.end {
        anchor.checked_sub(edit.len())?.checked_add(inserted)?
    } else {
        edit.start
    };
    Some(shifted.min(new_count.checked_sub(1)?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retains_same_row_after_prior_edit() {
        assert_eq!(scroll_anchor_after_edit(4, 1..1, 3, 8), Some(7));
    }

    #[test]
    fn selects_prior_row_when_tail_is_removed() {
        assert_eq!(scroll_anchor_after_edit(5, 3..6, 0, 6), Some(2));
    }

    #[test]
    fn reports_no_surviving_anchor() {
        assert_eq!(scroll_anchor_after_edit(0, 0..1, 0, 1), None);
    }
}
