//! Build a maximal bipartite matching by selecting compatible edges in supplied priority order.

/// Build a maximal bipartite matching by selecting compatible edges in supplied priority order.
///
/// Edges are ordered highest priority first; result is maximal, not necessarily maximum cardinality.
#[must_use]
pub fn matching_greedy_by_priority(
    left_size: usize,
    right_size: usize,
    edges: &[(usize, usize)],
) -> Option<Vec<(usize, usize)>> {
    let mut left_used = std::collections::BTreeSet::new();
    let mut right_used = std::collections::BTreeSet::new();
    let mut matching = Vec::new();
    for &(left, right) in edges {
        if left >= left_size || right >= right_size {
            return None;
        }
        if !left_used.contains(&left) && !right_used.contains(&right) {
            left_used.insert(left);
            right_used.insert(right);
            matching.push((left, right));
        }
    }
    Some(matching)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn handles_sparse_high_vertex_indexes() {
        assert_eq!(
            matching_greedy_by_priority(
                usize::MAX,
                usize::MAX,
                &[(usize::MAX.saturating_sub(1), 0)]
            ),
            Some(vec![(usize::MAX.saturating_sub(1), 0)])
        );
    }

    #[test]
    fn honors_priority_and_exclusivity() {
        assert_eq!(
            matching_greedy_by_priority(2, 2, &[(0, 0), (0, 1), (1, 0), (1, 1)]),
            Some(vec![(0, 0), (1, 1)])
        );
    }

    #[test]
    fn validates_edges_even_after_vertex_claimed() {
        assert_eq!(matching_greedy_by_priority(1, 1, &[(0, 0), (0, 1)]), None);
    }
}
