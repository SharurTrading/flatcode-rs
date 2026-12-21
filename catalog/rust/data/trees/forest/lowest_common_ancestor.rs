//! Find the nearest ancestor shared by two nodes in a validated parent-index forest.

/// Find the nearest ancestor shared by two nodes in a validated parent-index forest.
///
/// Both nodes and every parent chain must exist and be acyclic; unrelated trees have no shared ancestor.
#[must_use]
pub fn lowest_common_ancestor(
    parents: &[Option<usize>],
    left: usize,
    right: usize,
) -> Option<usize> {
    let depths = crate::forest_depths::forest_depths(parents)?;
    let (mut left, mut right) = (left, right);
    while depths.get(left)? > depths.get(right)? {
        left = parents[left]?;
    }
    while depths[right] > depths[left] {
        right = parents[right]?;
    }
    while left != right {
        left = parents[left]?;
        right = parents[right]?;
    }
    Some(left)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_nearest_shared_ancestor() {
        assert_eq!(
            [
                lowest_common_ancestor(&[None, Some(0), Some(0), Some(1)], 3, 2),
                lowest_common_ancestor(&[None, Some(0), Some(1)], 2, 1)
            ],
            [Some(0), Some(1)]
        );
    }

    #[test]
    fn rejects_different_trees() {
        assert_eq!(lowest_common_ancestor(&[None, None], 0, 1), None);
    }
}
