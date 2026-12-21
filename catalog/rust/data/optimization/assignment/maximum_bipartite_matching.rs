//! Find a maximum-cardinality one-to-one matching using augmenting paths.

use std::collections::{BTreeMap, BTreeSet, VecDeque};

/// Find a maximum-cardinality one-to-one matching using augmenting paths.
///
/// Visit left vertices in ascending order and their neighbors in input order. Duplicate edges are allowed. Out-of-range indexes return None.
#[must_use]
pub fn maximum_bipartite_matching(
    left_size: usize,
    right_size: usize,
    edges: &[(usize, usize)],
) -> Option<Vec<(usize, usize)>> {
    // Store only connected vertices. Declared sizes may include large unused ID ranges.
    let mut adjacent = BTreeMap::<usize, Vec<usize>>::new();
    for &(left, right) in edges {
        if left >= left_size || right >= right_size {
            return None;
        }
        adjacent.entry(left).or_default().push(right);
    }
    let mut left_match = BTreeMap::new();
    let mut right_match = BTreeMap::new();
    for &root in adjacent.keys() {
        let mut visited_left = BTreeSet::from([root]);
        let mut parents = BTreeMap::new();
        let mut queue = VecDeque::from([root]);
        let mut endpoint = None;
        'search: while let Some(left) = queue.pop_front() {
            for &right in &adjacent[&left] {
                if parents.contains_key(&right) {
                    continue;
                }
                parents.insert(right, left);
                if let Some(&next) = right_match.get(&right) {
                    if visited_left.insert(next) {
                        queue.push_back(next);
                    }
                } else {
                    endpoint = Some(right);
                    break 'search;
                }
            }
        }
        // Flip every matched edge on the path back to the unmatched root.
        while let Some(right) = endpoint {
            let left = parents[&right];
            right_match.insert(right, left);
            endpoint = left_match.insert(left, right);
        }
    }
    Some(left_match.into_iter().collect())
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
    fn visits_left_vertices_by_index_even_when_edges_arrive_in_reverse() {
        assert_eq!(
            maximum_bipartite_matching(2, 1, &[(1, 0), (0, 0)]),
            Some(vec![(0, 0)])
        );
    }

    #[test]
    fn follows_input_order_for_equivalent_neighbors() {
        assert_eq!(
            maximum_bipartite_matching(1, 2, &[(0, 1), (0, 0)]),
            Some(vec![(0, 1)])
        );
    }

    #[test]
    fn sparse_inputs_do_not_allocate_for_isolated_vertices() {
        assert_eq!(
            maximum_bipartite_matching(usize::MAX, usize::MAX, &[]),
            Some(vec![])
        );
        assert_eq!(
            maximum_bipartite_matching(usize::MAX, usize::MAX, &[(3, 7)]),
            Some(vec![(3, 7)])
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
