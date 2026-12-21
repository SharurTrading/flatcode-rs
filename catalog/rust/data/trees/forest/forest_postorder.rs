//! Visit every child before its parent, preserving ascending sibling and root ordering.

/// Visit every child before its parent, preserving ascending sibling and root ordering.
///
/// Parents must form a valid zero-based forest.
#[must_use]
pub fn forest_postorder(parents: &[Option<usize>]) -> Option<Vec<usize>> {
    let mut children = vec![Vec::new(); parents.len()];
    let mut roots = Vec::new();
    for (node, parent) in parents.iter().copied().enumerate() {
        if let Some(parent) = parent {
            children.get_mut(parent)?.push(node);
        } else {
            roots.push(node);
        }
    }
    let mut stack: Vec<_> = roots.into_iter().rev().map(|node| (node, false)).collect();
    let mut order = Vec::with_capacity(parents.len());
    while let Some((node, expanded)) = stack.pop() {
        if expanded {
            order.push(node);
        } else {
            stack.push((node, true));
            stack.extend(children[node].iter().rev().map(|&child| (child, false)));
        }
    }
    (order.len() == parents.len()).then_some(order)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn visits_children_before_parents_in_sibling_order() {
        assert_eq!(
            forest_postorder(&[None, Some(0), Some(0), Some(1), None]),
            Some(vec![3, 1, 2, 0, 4])
        );
    }

    #[test]
    fn rejects_rootless_cycles() {
        assert_eq!(forest_postorder(&[Some(0), None]), None);
    }
}
