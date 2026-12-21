//! Return each subtree's contiguous range in deterministic forest preorder.

/// Return each subtree's contiguous range in deterministic forest preorder.
///
/// Preorder uses ascending root and sibling indexes; each range includes the subtree root.
#[must_use]
pub fn forest_subtree_spans(parents: &[Option<usize>]) -> Option<Vec<std::ops::Range<usize>>> {
    let order = crate::forest_preorder::forest_preorder(parents)?;
    let sizes = crate::forest_subtree_sizes::forest_subtree_sizes(parents)?;
    let mut spans = vec![0..0; parents.len()];
    for (position, node) in order.into_iter().enumerate() {
        spans[node] = position..position.checked_add(sizes[node])?;
    }
    Some(spans)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn returns_contiguous_subtree_ranges() {
        assert_eq!(
            forest_subtree_spans(&[Some(2), None, Some(1), Some(1), None]),
            Some(vec![2..3, 0..4, 1..3, 3..4, 4..5])
        );
    }

    #[test]
    fn rejects_invalid_parent_chain() {
        assert_eq!(forest_subtree_spans(&[Some(0)]), None);
    }
}
