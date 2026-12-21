//! Return nodes visible in an expanded-or-collapsed hierarchical forest.

/// Return nodes visible in an expanded-or-collapsed hierarchical forest.
///
/// Each node has one collapse flag; collapsed nodes remain visible but hide all descendants; parent indexes must form a forest.
#[must_use]
pub fn visible_forest_nodes(parents: &[Option<usize>], collapsed: &[bool]) -> Option<Vec<usize>> {
    if parents.len() != collapsed.len() {
        return None;
    }
    let order = crate::forest_preorder::forest_preorder(parents)?;
    let mut visible = vec![false; parents.len()];
    let mut output = Vec::new();
    for index in order {
        visible[index] = parents[index].is_none_or(|parent| visible[parent] && !collapsed[parent]);
        if visible[index] {
            output.push(index);
        }
    }
    Some(output)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retains_collapsed_node_but_hides_all_descendants() {
        assert_eq!(
            visible_forest_nodes(
                &[None, Some(0), Some(1), Some(0), None],
                &[false, true, false, false, false]
            ),
            Some(vec![0, 1, 3, 4])
        );
    }

    #[test]
    fn rejects_missing_collapse_flags() {
        assert_eq!(visible_forest_nodes(&[None], &[]), None);
    }
}
