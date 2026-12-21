//! Visit every node in a parent-index forest before its children.

/// Visit every node in a parent-index forest before its children.
///
/// Roots and siblings are visited in ascending node-index order; cycles and invalid endpoints are rejected.
#[must_use]
pub fn forest_preorder(parents: &[Option<usize>]) -> Option<Vec<usize>> {
    let mut children = vec![Vec::new(); parents.len()];
    let mut roots = Vec::new();
    for (index, parent) in parents.iter().copied().enumerate() {
        if let Some(parent) = parent {
            children.get_mut(parent)?.push(index);
        } else {
            roots.push(index);
        }
    }
    let mut stack: Vec<_> = roots.into_iter().rev().collect();
    let mut order = Vec::with_capacity(parents.len());
    while let Some(node) = stack.pop() {
        order.push(node);
        stack.extend(children[node].iter().rev().copied());
    }
    (order.len() == parents.len()).then_some(order)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn visits_parents_before_children() {
        assert_eq!(
            forest_preorder(&[Some(2), None, Some(1), Some(1), None]),
            Some(vec![1, 2, 0, 3, 4])
        );
    }

    #[test]
    fn rejects_rootless_cycle() {
        assert_eq!(forest_preorder(&[None, Some(2), Some(1)]), None);
    }
}
