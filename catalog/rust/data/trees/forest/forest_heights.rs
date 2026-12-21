//! Calculate each node's maximal distance to a descendant leaf.

/// Calculate each node's maximal distance to a descendant leaf.
///
/// Leaves have height zero; every parent chain must form a valid acyclic forest.
#[must_use]
pub fn forest_heights(parents: &[Option<usize>]) -> Option<Vec<usize>> {
    let order = crate::forest_preorder::forest_preorder(parents)?;
    let mut heights = vec![0_usize; parents.len()];
    for node in order.into_iter().rev() {
        if let Some(parent) = parents[node] {
            heights[parent] = heights[parent].max(heights[node].checked_add(1)?);
        }
    }
    Some(heights)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_deepest_descendant_not_total_children() {
        assert_eq!(
            forest_heights(&[None, Some(0), Some(1), Some(0)]),
            Some(vec![2, 1, 0, 0])
        );
    }

    #[test]
    fn rejects_invalid_parent_graph() {
        assert_eq!(forest_heights(&[Some(1), Some(0)]), None);
    }
}
