//! Label every node with its root node index.

/// Label every node with its root node index.
///
/// Parents must form a valid forest; output order corresponds to original node indexes.
#[must_use]
pub fn forest_root_labels(parents: &[Option<usize>]) -> Option<Vec<usize>> {
    let order = crate::forest_preorder::forest_preorder(parents)?;
    let mut roots = vec![0; parents.len()];
    for index in order {
        roots[index] = parents[index].map_or(index, |parent| roots[parent]);
    }
    Some(roots)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn labels_all_nodes_with_owning_root() {
        assert_eq!(
            forest_root_labels(&[Some(2), None, Some(1), None, Some(3)]),
            Some(vec![1, 1, 1, 3, 3])
        );
    }

    #[test]
    fn rejects_invalid_forest() {
        assert_eq!(forest_root_labels(&[Some(1)]), None);
    }
}
