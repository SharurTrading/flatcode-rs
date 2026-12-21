//! Find the unique path between two nodes in a parent-index forest.

use crate::lowest_common_ancestor::{AncestorError, lowest_common_ancestor};

/// Find the unique path including both endpoints and their nearest common ancestor.
///
/// Returns a valid absent result when the nodes belong to different trees.
///
/// # Errors
/// Reports an unknown node or invalid parent forest.
pub fn forest_path_between(
    parents: &[Option<usize>],
    from: usize,
    to: usize,
) -> Result<Option<Vec<usize>>, AncestorError> {
    let Some(ancestor) = lowest_common_ancestor(parents, from, to)? else {
        return Ok(None);
    };
    let mut path = Vec::new();
    let mut cursor = from;
    while cursor != ancestor {
        path.push(cursor);
        cursor = parents
            .get(cursor)
            .copied()
            .flatten()
            .ok_or(AncestorError::InvalidForest)?;
    }
    path.push(ancestor);
    let mut tail = Vec::new();
    cursor = to;
    while cursor != ancestor {
        tail.push(cursor);
        cursor = parents
            .get(cursor)
            .copied()
            .flatten()
            .ok_or(AncestorError::InvalidForest)?;
    }
    path.extend(tail.into_iter().rev());
    Ok(Some(path))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn joins_paths_through_nearest_common_ancestor() {
        assert_eq!(
            forest_path_between(&[None, Some(0), Some(0), Some(1), Some(2)], 3, 4),
            Ok(Some(vec![3, 1, 0, 2, 4]))
        );
    }

    #[test]
    fn handles_same_node_and_unrelated_trees() {
        assert_eq!(forest_path_between(&[None], 0, 0), Ok(Some(vec![0])));
        assert_eq!(forest_path_between(&[None, None], 0, 1), Ok(None));
    }

    #[test]
    fn distinguishes_unknown_nodes_and_invalid_forests() {
        assert_eq!(
            forest_path_between(&[None], 0, 1),
            Err(AncestorError::UnknownNode(1))
        );
        assert_eq!(
            forest_path_between(&[None, Some(1)], 0, 0),
            Err(AncestorError::InvalidForest)
        );
    }
}
