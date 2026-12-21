//! Enumerate root-to-leaf paths in preorder, subject to a total output-node budget.

/// Enumerate root-to-leaf paths in preorder, subject to a total output-node budget.
///
/// Node indexes form a valid parent forest; each leaf produces one inclusive root-to-leaf path.
#[must_use]
pub fn forest_leaf_paths(
    parents: &[Option<usize>],
    max_path_nodes: usize,
) -> Option<Vec<Vec<usize>>> {
    let order = crate::forest_preorder::forest_preorder(parents)?;
    let mut has_child = vec![false; parents.len()];
    for &parent in parents.iter().flatten() {
        has_child[parent] = true;
    }
    let mut total = 0_usize;
    let mut paths = Vec::new();
    for node in order {
        if has_child[node] {
            continue;
        }
        let mut path = Vec::new();
        let mut cursor = Some(node);
        while let Some(index) = cursor {
            total = total.checked_add(1)?;
            if total > max_path_nodes {
                return None;
            }
            path.push(index);
            cursor = parents[index];
        }
        path.reverse();
        paths.push(path);
    }
    Some(paths)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enumerates_leaf_paths_in_preorder() {
        assert_eq!(
            forest_leaf_paths(&[None, Some(0), Some(0), Some(1), None], 6),
            Some(vec![vec![0, 1, 3], vec![0, 2], vec![4]])
        );
    }

    #[test]
    fn rejects_excess_total_output_size() {
        assert_eq!(forest_leaf_paths(&[None, Some(0), Some(0)], 3), None);
    }
}
