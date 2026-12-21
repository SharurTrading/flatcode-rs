//! Count nodes in every subtree including its root.

/// Count nodes in every subtree including its root.
///
/// Parents must form an acyclic forest; node indexes may be arbitrary.
#[must_use]
pub fn forest_subtree_sizes(parents: &[Option<usize>]) -> Option<Vec<usize>> {
    let order = crate::forest_preorder::forest_preorder(parents)?;
    let mut sizes = vec![1_usize; parents.len()];
    for index in order.into_iter().rev() {
        if let Some(parent) = parents[index] {
            sizes[parent] = sizes[parent].checked_add(sizes[index])?;
        }
    }
    Some(sizes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accumulates_descendants_bottom_up() {
        assert_eq!(
            forest_subtree_sizes(&[Some(2), None, Some(1), Some(1), None]),
            Some(vec![1, 4, 2, 1, 1])
        );
    }

    #[test]
    fn rejects_cyclic_forest() {
        assert_eq!(forest_subtree_sizes(&[Some(0)]), None);
    }
}
