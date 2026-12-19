//! Least-cost route guided by a consistent estimate of remaining cost.

use crate::weighted_route::{RouteError, WeightedRoute, route_with_estimate, validate_routes};

/// Invalid heuristic or graph input.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HeuristicRouteError {
    /// The graph or route endpoints are invalid, or a cost overflows.
    Route(RouteError),
    /// The estimate array needs exactly one value for each vertex.
    EstimateCount,
    /// The estimate at the goal must be zero.
    NonzeroGoalEstimate,
    /// The remaining-cost estimates violate the edge consistency inequality.
    InconsistentEstimate {
        /// Edge source.
        from: usize,
        /// Edge destination.
        to: usize,
    },
}

/// Runs A* search with a validated consistent heuristic.
///
/// Row `v` lists directed edges `(destination, cost)`. Each estimate uses the
/// same units as edge costs. Every edge must satisfy
/// `estimate[from] <= weight + estimate[to]`; the target estimate must be zero.
/// Retains the first equal-cost path found, processing equal priorities by
/// accumulated cost and vertex index. Returns none for unreachable targets.
/// Requires memory for per-vertex tables and queued edge relaxations.
///
/// # Errors
/// Rejects an invalid graph, invalid query vertices, inconsistent or missing
/// estimates, nonzero goal estimate, or overflowing cost arithmetic.
pub fn heuristic_route(
    adjacency: &[Vec<(usize, u64)>],
    estimates: &[u64],
    start: usize,
    target: usize,
) -> Result<Option<WeightedRoute>, HeuristicRouteError> {
    validate_routes(adjacency, start, target).map_err(HeuristicRouteError::Route)?;
    if estimates.len() != adjacency.len() {
        return Err(HeuristicRouteError::EstimateCount);
    }
    if estimates[target] != 0 {
        return Err(HeuristicRouteError::NonzeroGoalEstimate);
    }
    for (from, edges) in adjacency.iter().enumerate() {
        for &(to, weight) in edges {
            if estimates[from] > weight.saturating_add(estimates[to]) {
                return Err(HeuristicRouteError::InconsistentEstimate { from, to });
            }
        }
    }
    route_with_estimate(adjacency, start, target, |node| estimates[node])
        .map_err(HeuristicRouteError::Route)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::weighted_route::weighted_route;

    #[test]
    fn follows_the_cheaper_route_despite_a_direct_edge() {
        let graph = [vec![(2, 10), (1, 4)], vec![(2, 3)], vec![]];
        assert_eq!(
            heuristic_route(&graph, &[7, 3, 0], 0, 2),
            Ok(Some(WeightedRoute {
                vertices: vec![0, 1, 2],
                total_cost: 7
            }))
        );
    }

    #[test]
    fn consistent_estimates_match_reference_route_costs() {
        for first in 0..=3_u64 {
            for second in 0..=3_u64 {
                for direct in 0..=3_u64 {
                    let graph = [vec![(1, first), (2, direct)], vec![(2, second)], vec![]];
                    let estimate = [direct.min(first.saturating_add(second)), second, 0];
                    let reference = weighted_route(&graph, 0, 2).expect("valid graph");
                    let actual =
                        heuristic_route(&graph, &estimate, 0, 2).expect("consistent estimate");
                    assert_eq!(
                        actual.map(|route| route.total_cost),
                        reference.map(|route| route.total_cost)
                    );
                }
            }
        }
    }

    #[test]
    fn rejects_missing_and_nonzero_goal_estimates() {
        assert_eq!(
            heuristic_route(&[vec![]], &[], 0, 0),
            Err(HeuristicRouteError::EstimateCount)
        );
        assert_eq!(
            heuristic_route(&[vec![]], &[1], 0, 0),
            Err(HeuristicRouteError::NonzeroGoalEstimate)
        );
    }

    #[test]
    fn rejects_an_inconsistent_estimate_even_in_a_disconnected_component() {
        let graph = [vec![], vec![(0, 1)]];
        assert_eq!(
            heuristic_route(&graph, &[0, 2], 0, 0),
            Err(HeuristicRouteError::InconsistentEstimate { from: 1, to: 0 })
        );
    }

    #[test]
    fn validates_endpoints_before_accessing_estimates() {
        let graph = [vec![(1, 1)]];
        assert_eq!(
            heuristic_route(&graph, &[0], 0, 0),
            Err(HeuristicRouteError::Route(RouteError::InvalidEdge {
                from: 0,
                to: 1
            }))
        );
    }

    #[test]
    fn maximum_weights_and_estimates_do_not_overflow_the_consistency_check() {
        let graph = [vec![(1, u64::MAX)], vec![(2, u64::MAX)], vec![]];
        assert_eq!(
            heuristic_route(&graph, &[u64::MAX, u64::MAX, 0], 0, 2),
            Ok(Some(WeightedRoute {
                vertices: vec![0, 1, 2],
                total_cost: u128::from(u64::MAX).saturating_mul(2),
            }))
        );
    }

    #[test]
    fn returns_none_for_a_disconnected_goal() {
        assert_eq!(heuristic_route(&[vec![], vec![]], &[9, 0], 0, 1), Ok(None));
    }
}
