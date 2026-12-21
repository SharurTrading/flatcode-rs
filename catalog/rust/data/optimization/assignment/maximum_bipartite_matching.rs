//! Find a maximum-cardinality one-to-one matching using augmenting paths.

/// Find a maximum-cardinality one-to-one matching using augmenting paths.
///
/// Vertex indexes are zero-based on each side; repeated edges are accepted; tie resolution follows input edge order.
#[must_use]
pub fn maximum_bipartite_matching(
    left_size: usize,
    right_size: usize,
    edges: &[(usize, usize)],
) -> Option<Vec<(usize, usize)>> {
    let mut adjacent = vec![Vec::new(); left_size];
    for &(left, right) in edges {
        if right >= right_size {
            return None;
        }
        adjacent.get_mut(left)?.push(right);
    }
    let mut left_match: Vec<Option<usize>> = vec![None; left_size];
    let mut right_match: Vec<Option<usize>> = vec![None; right_size];
    for root in 0..left_size {
        if left_match[root].is_some() {
            continue;
        }
        let mut visited_left = vec![false; left_size];
        let mut parents: Vec<Option<usize>> = vec![None; right_size];
        let mut queue = std::collections::VecDeque::from([root]);
        visited_left[root] = true;
        let mut endpoint = None;
        'search: while let Some(left) = queue.pop_front() {
            for &right in &adjacent[left] {
                if parents[right].is_some() {
                    continue;
                }
                parents[right] = Some(left);
                if let Some(next) = right_match[right] {
                    if !visited_left[next] {
                        visited_left[next] = true;
                        queue.push_back(next);
                    }
                } else {
                    endpoint = Some(right);
                    break 'search;
                }
            }
        }
        if let Some(mut right) = endpoint {
            loop {
                let left = parents[right]?;
                right_match[right] = Some(left);
                let previous = left_match[left].replace(right);
                if let Some(previous) = previous {
                    right = previous;
                } else {
                    break;
                }
            }
        }
    }
    Some(
        left_match
            .into_iter()
            .enumerate()
            .filter_map(|(left, right)| right.map(|right| (left, right)))
            .collect(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reassigns_prior_match_to_increase_cardinality() {
        assert_eq!(
            maximum_bipartite_matching(2, 2, &[(0, 0), (0, 1), (1, 0)]),
            Some(vec![(0, 1), (1, 0)])
        );
    }

    #[test]
    fn ignores_duplicate_edges_and_unmatched_vertices() {
        assert_eq!(
            maximum_bipartite_matching(3, 1, &[(1, 0), (1, 0)]),
            Some(vec![(1, 0)])
        );
    }

    #[test]
    fn rejects_invalid_endpoint() {
        assert_eq!(maximum_bipartite_matching(1, 1, &[(1, 0)]), None);
    }

    #[test]
    fn matches_exhaustive_two_by_three_edge_subsets() {
        for mask in 0..64_u8 {
            let edges: Vec<_> = (0..6)
                .filter(|&edge| mask & (1 << edge) != 0)
                .map(|edge| (edge / 3, edge % 3))
                .collect();
            let matching = maximum_bipartite_matching(2, 3, &edges).expect("valid graph");
            let mut left = std::collections::BTreeSet::new();
            let mut right = std::collections::BTreeSet::new();
            for &(a, b) in &matching {
                assert!(edges.contains(&(a, b)));
                assert!(left.insert(a));
                assert!(right.insert(b));
            }
            let expected = if edges
                .iter()
                .any(|&(a, b)| edges.iter().any(|&(c, d)| a != c && b != d))
            {
                2
            } else {
                usize::from(!edges.is_empty())
            };
            assert_eq!(matching.len(), expected);
        }
    }
}
