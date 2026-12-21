//! Find the nearest ancestor shared by two nodes in a validated parent-index forest.

/// Why a common ancestor query could not be evaluated.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AncestorError {
    /// The supplied node is outside the forest.
    UnknownNode(usize),
    /// The parent links contain a cycle or an out-of-bounds parent.
    InvalidForest,
}

/// Find the nearest shared ancestor, counting a node as its own ancestor.
///
/// Returns `Ok(None)` for nodes in different trees.
///
/// # Errors
/// Returns the missing node index or reports an invalid parent chain.
pub fn lowest_common_ancestor(
    parents: &[Option<usize>],
    mut left: usize,
    mut right: usize,
) -> Result<Option<usize>, AncestorError> {
    for node in [left, right] {
        if node >= parents.len() {
            return Err(AncestorError::UnknownNode(node));
        }
    }
    let depths =
        crate::forest_depths::forest_depths(parents).ok_or(AncestorError::InvalidForest)?;
    while depths[left] > depths[right] {
        left = parents[left].ok_or(AncestorError::InvalidForest)?;
    }
    while depths[right] > depths[left] {
        right = parents[right].ok_or(AncestorError::InvalidForest)?;
    }
    while left != right {
        let (Some(a), Some(b)) = (parents[left], parents[right]) else {
            return Ok(None);
        };
        left = a;
        right = b;
    }
    Ok(Some(left))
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
            [Ok(Some(0)), Ok(Some(1))]
        );
    }

    #[test]
    fn different_trees_have_no_shared_ancestor() {
        assert_eq!(lowest_common_ancestor(&[None, None], 0, 1), Ok(None));
    }

    #[test]
    fn distinguishes_unknown_nodes_from_disjoint_trees() {
        assert_eq!(
            lowest_common_ancestor(&[None], 0, 1),
            Err(AncestorError::UnknownNode(1))
        );
    }

    #[test]
    fn rejects_invalid_parent_links_even_outside_the_query() {
        assert_eq!(
            lowest_common_ancestor(&[None, Some(1)], 0, 0),
            Err(AncestorError::InvalidForest)
        );
    }
}
