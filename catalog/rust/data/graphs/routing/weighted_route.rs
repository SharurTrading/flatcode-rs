//! Least-cost directed route with nonnegative weights.

use std::{cmp::Reverse, collections::BinaryHeap};

/// Invalid route input or unrepresentable cost.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RouteError {
    /// The query vertex is outside the adjacency list.
    UnknownVertex(usize),
    /// An edge references a vertex outside the adjacency list.
    InvalidEdge {
        /// Index of the outgoing adjacency row.
        from: usize,
        /// Invalid destination index.
        to: usize,
    },
    /// Accumulated cost exceeds `u128`.
    CostOverflow,
}

/// A least-cost route between two vertices.
#[derive(Debug, PartialEq, Eq)]
pub struct WeightedRoute {
    /// Vertices on the route, including both endpoints.
    pub vertices: Vec<usize>,
    /// Exact total weight of the route.
    pub total_cost: u128,
}

/// Finds a minimum-cost path, or none when the destination is unreachable.
///
/// Row `v` contains directed edges from vertex `v` as `(destination, cost)`.
/// Weights may be zero. The first equal-cost path discovered is retained,
/// with equal-cost heap entries ordered by vertex index.
/// Requires memory for vertex-sized tables and queued edge relaxations.
///
/// # Errors
/// Rejects out-of-range query vertices, invalid edges anywhere in the graph,
/// and overflowing cost arithmetic.
pub fn weighted_route(
    adjacency: &[Vec<(usize, u64)>],
    start: usize,
    target: usize,
) -> Result<Option<WeightedRoute>, RouteError> {
    validate_routes(adjacency, start, target)?;
    route_with_estimate(adjacency, start, target, |_| 0)
}

pub(crate) fn validate_routes(
    adjacency: &[Vec<(usize, u64)>],
    start: usize,
    target: usize,
) -> Result<(), RouteError> {
    for vertex in [start, target] {
        if vertex >= adjacency.len() {
            return Err(RouteError::UnknownVertex(vertex));
        }
    }
    for (from, edges) in adjacency.iter().enumerate() {
        for &(to, _) in edges {
            if to >= adjacency.len() {
                return Err(RouteError::InvalidEdge { from, to });
            }
        }
    }
    Ok(())
}

pub(crate) fn route_with_estimate(
    adjacency: &[Vec<(usize, u64)>],
    start: usize,
    target: usize,
    estimate: impl Fn(usize) -> u64,
) -> Result<Option<WeightedRoute>, RouteError> {
    let mut costs = vec![None; adjacency.len()];
    let mut predecessor = vec![None; adjacency.len()];
    let mut pending = BinaryHeap::new();
    costs[start] = Some(0);
    pending.push(Reverse((u128::from(estimate(start)), 0_u128, start)));

    while let Some(Reverse((_, cost, node))) = pending.pop() {
        if costs[node] != Some(cost) {
            continue;
        }
        if node == target {
            let mut vertices = vec![target];
            let mut current = target;
            while let Some(parent) = predecessor[current] {
                vertices.push(parent);
                current = parent;
            }
            vertices.reverse();
            return Ok(Some(WeightedRoute {
                vertices,
                total_cost: cost,
            }));
        }
        for &(neighbor, weight) in &adjacency[node] {
            let candidate = cost
                .checked_add(u128::from(weight))
                .ok_or(RouteError::CostOverflow)?;
            if costs[neighbor].is_none_or(|current| candidate < current) {
                costs[neighbor] = Some(candidate);
                predecessor[neighbor] = Some(node);
                let priority = candidate
                    .checked_add(u128::from(estimate(neighbor)))
                    .ok_or(RouteError::CostOverflow)?;
                pending.push(Reverse((priority, candidate, neighbor)));
            }
        }
    }
    Ok(None)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn replaces_an_expensive_direct_route_with_a_cheaper_multi_edge_path() {
        let graph = [
            vec![(3, 12), (1, 2), (2, 6)],
            vec![(2, 1)],
            vec![(3, 3)],
            vec![],
        ];
        assert_eq!(
            weighted_route(&graph, 0, 3),
            Ok(Some(WeightedRoute {
                vertices: vec![0, 1, 2, 3],
                total_cost: 6,
            }))
        );
    }

    #[test]
    fn equal_cost_routes_and_zero_weight_cycles_terminate_deterministically() {
        let graph = [
            vec![(2, 0), (1, 0)],
            vec![(0, 0), (3, 5)],
            vec![(1, 0), (3, 5)],
            vec![],
        ];
        assert_eq!(
            weighted_route(&graph, 0, 3),
            Ok(Some(WeightedRoute {
                vertices: vec![0, 1, 3],
                total_cost: 5,
            }))
        );
    }

    #[test]
    fn maximum_edge_weights_can_be_summed_exactly() {
        let graph = [vec![(1, u64::MAX)], vec![(2, u64::MAX)], vec![]];
        assert_eq!(
            weighted_route(&graph, 0, 2),
            Ok(Some(WeightedRoute {
                vertices: vec![0, 1, 2],
                total_cost: u128::from(u64::MAX).saturating_mul(2),
            }))
        );
    }

    #[test]
    fn self_route_is_zero_and_reverse_direction_need_not_exist() {
        let graph = [vec![(1, 4)], vec![]];
        assert_eq!(weighted_route(&graph, 1, 0), Ok(None));
        assert_eq!(
            weighted_route(&graph, 1, 1),
            Ok(Some(WeightedRoute {
                vertices: vec![1],
                total_cost: 0,
            }))
        );
    }

    #[test]
    fn rejects_out_of_bounds_query_vertices() {
        assert_eq!(weighted_route(&[], 0, 0), Err(RouteError::UnknownVertex(0)));
        assert_eq!(
            weighted_route(&[vec![]], 0, 1),
            Err(RouteError::UnknownVertex(1))
        );
    }

    #[test]
    fn validates_edges_in_disconnected_rows_even_for_a_trivial_route() {
        assert_eq!(
            weighted_route(&[vec![], vec![(2, 3)]], 0, 0),
            Err(RouteError::InvalidEdge { from: 1, to: 2 })
        );
    }

    #[test]
    fn matches_direct_and_two_edge_candidates_over_small_weighted_triangles() {
        for a in 0..=3_u64 {
            for b in 0..=3_u64 {
                for c in 0..=3_u64 {
                    let graph = [vec![(1, a), (2, b)], vec![(2, c)], vec![(0, 0)]];
                    let route = weighted_route(&graph, 0, 2)
                        .expect("valid triangle")
                        .expect("reachable");
                    assert_eq!(route.total_cost, u128::from(b.min(a.saturating_add(c))));
                    let route_cost = route
                        .vertices
                        .windows(2)
                        .map(|edge| {
                            graph[edge[0]]
                                .iter()
                                .find(|&&(to, _)| to == edge[1])
                                .map(|&(_, cost)| u128::from(cost))
                                .expect("edge exists")
                        })
                        .sum::<u128>();
                    assert_eq!(route_cost, route.total_cost);
                    assert_eq!(route.vertices.first(), Some(&0));
                    assert_eq!(route.vertices.last(), Some(&2));
                }
            }
        }
    }
}
