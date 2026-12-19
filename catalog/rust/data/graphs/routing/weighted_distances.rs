//! Minimum directed path costs from one source to every vertex.
//!
//! ```rust
//! use app_components::weighted_distances::weighted_distances;
//! let graph = [vec![(1, 3), (2, 10)], vec![(2, 4)], vec![], vec![]];
//! let distances = weighted_distances(&graph, 0, |edge| *edge);
//! assert_eq!(distances, Ok(vec![Some(0), Some(3), Some(7), None]));
//! ```

use std::{cmp::Reverse, collections::BinaryHeap};

/// Invalid distance input or unrepresentable cost.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DistanceError {
    /// The start vertex is outside the adjacency list.
    UnknownVertex(usize),
    /// An edge references a vertex outside the adjacency list.
    InvalidEdge {
        /// Index of the outgoing adjacency row.
        from: usize,
        /// Position of the edge within that row.
        edge_index: usize,
        /// Invalid destination index.
        to: usize,
    },
    /// Accumulated cost exceeds `u128`.
    CostOverflow,
}

/// Computes minimum costs in one Dijkstra pass without constructing paths.
///
/// Row `v` contains directed edges from vertex `v`. The projection must return
/// the same `(destination, weight)` each time it reads an edge. Costs are exact
/// sums in the caller's consistent weight unit and may be zero. The returned
/// vector is indexed by destination, with `Some(0)` at `start` and `None` for
/// unreachable vertices.
///
/// With `V` vertices, `E` edges and a constant-time projection, work is
/// O(V + E log(E+1)) and memory is O(V + E) for distances and queued relaxations.
/// A settled shortest path can be simple, so a candidate extension costs at
/// most `V * u64::MAX`, which fits in `u128` on supported Rust targets.
///
/// # Errors
/// Rejects an invalid start or edge anywhere in the graph before searching.
/// Also checks accumulated cost arithmetic for overflow.
pub fn weighted_distances<E>(
    adjacency: &[Vec<E>],
    start: usize,
    project: impl Fn(&E) -> (usize, u64),
) -> Result<Vec<Option<u128>>, DistanceError> {
    if start >= adjacency.len() {
        return Err(DistanceError::UnknownVertex(start));
    }
    for (from, edges) in adjacency.iter().enumerate() {
        for (edge_index, edge) in edges.iter().enumerate() {
            let (to, _) = project(edge);
            if to >= adjacency.len() {
                return Err(DistanceError::InvalidEdge {
                    from,
                    edge_index,
                    to,
                });
            }
        }
    }

    let mut distances = vec![None; adjacency.len()];
    let mut pending = BinaryHeap::new();
    distances[start] = Some(0);
    pending.push(Reverse((0_u128, start)));

    while let Some(Reverse((cost, from))) = pending.pop() {
        if distances[from] != Some(cost) {
            continue;
        }
        for (edge_index, edge) in adjacency[from].iter().enumerate() {
            let (to, weight) = project(edge);
            let current = distances.get_mut(to).ok_or(DistanceError::InvalidEdge {
                from,
                edge_index,
                to,
            })?;
            let candidate = cost
                .checked_add(u128::from(weight))
                .ok_or(DistanceError::CostOverflow)?;
            if current.is_none_or(|best| candidate < best) {
                *current = Some(candidate);
                pending.push(Reverse((candidate, to)));
            }
        }
    }
    Ok(distances)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn finds_cheaper_detours_and_unreachable_vertices_in_one_pass() {
        let graph = [
            vec![(1, 2), (2, 9), (3, 12)],
            vec![(2, 1)],
            vec![(3, 4)],
            vec![],
            vec![(0, 1)],
        ];
        let projected = RefCell::new(Vec::new());
        assert_eq!(
            weighted_distances(&graph, 0, |edge| {
                projected.borrow_mut().push(*edge);
                *edge
            }),
            Ok(vec![Some(0), Some(2), Some(3), Some(7), None])
        );
        assert_eq!(
            projected.into_inner(),
            [
                (1, 2),
                (2, 9),
                (3, 12),
                (2, 1),
                (3, 4),
                (0, 1),
                (1, 2),
                (2, 9),
                (3, 12),
                (2, 1),
                (3, 4),
            ]
        );
    }

    #[test]
    fn projects_caller_owned_edges_without_copying_them() {
        struct Link {
            destination: usize,
            travel_ticks: u64,
        }

        let graph = [
            vec![Link {
                destination: 1,
                travel_ticks: 8,
            }],
            vec![],
        ];
        assert_eq!(
            weighted_distances(&graph, 0, |link| (link.destination, link.travel_ticks)),
            Ok(vec![Some(0), Some(8)])
        );
    }

    #[test]
    fn equal_cost_alternatives_parallel_edges_and_zero_cycles_terminate() {
        let graph = [
            vec![(0, 0), (1, 2), (1, 0), (2, 0)],
            vec![(0, 0), (3, 5)],
            vec![(1, 0), (3, 5)],
            vec![],
        ];
        assert_eq!(
            weighted_distances(&graph, 0, |edge| *edge),
            Ok(vec![Some(0), Some(0), Some(0), Some(5)])
        );
    }

    #[test]
    fn accumulates_maximum_unsigned_weights_exactly() {
        let graph = [
            vec![(1, u64::MAX)],
            vec![(2, u64::MAX)],
            vec![(0, u64::MAX)],
        ];
        assert_eq!(
            weighted_distances(&graph, 0, |edge| *edge),
            Ok(vec![
                Some(0),
                Some(u128::from(u64::MAX)),
                Some(u128::from(u64::MAX) * 2),
            ])
        );
    }

    #[test]
    fn rejects_an_invalid_start_in_empty_and_nonempty_graphs() {
        let graph: [Vec<(usize, u64)>; 0] = [];
        assert_eq!(
            weighted_distances(&graph, 0, |edge| *edge),
            Err(DistanceError::UnknownVertex(0))
        );
        assert_eq!(
            weighted_distances(&[vec![]], 1, |edge| *edge),
            Err(DistanceError::UnknownVertex(1))
        );
    }

    #[test]
    fn rejects_the_invalid_edge_position_in_a_disconnected_row_before_searching() {
        let graph = [vec![(1, 3)], vec![], vec![(2, 0), (3, 4)]];
        let projected = RefCell::new(Vec::new());
        assert_eq!(
            weighted_distances(&graph, 0, |edge| {
                projected.borrow_mut().push(*edge);
                *edge
            }),
            Err(DistanceError::InvalidEdge {
                from: 2,
                edge_index: 1,
                to: 3,
            })
        );
        assert_eq!(projected.into_inner(), [(1, 3), (2, 0), (3, 4)]);
    }

    fn enumerate_simple_paths(
        graph: &[Vec<(usize, u64)>],
        from: usize,
        cost: u128,
        visited: &mut [bool],
        best: &mut [Option<u128>],
    ) {
        best[from] = Some(best[from].map_or(cost, |previous| previous.min(cost)));
        visited[from] = true;
        for &(to, weight) in &graph[from] {
            if !visited[to] {
                let candidate = cost
                    .checked_add(u128::from(weight))
                    .expect("small graph path cost");
                enumerate_simple_paths(graph, to, candidate, visited, best);
            }
        }
        visited[from] = false;
    }

    #[test]
    fn every_small_weighted_triangle_matches_enumerated_simple_paths() {
        let edges = [(0, 1), (0, 2), (1, 0), (1, 2), (2, 0), (2, 1)];
        let weights = [None, Some(0), Some(1), Some(2)];
        for mut combination in 0..weights.len().pow(6) {
            let mut graph = [vec![], vec![], vec![]];
            for (from, to) in edges {
                if let Some(weight) = weights[combination % weights.len()] {
                    graph[from].push((to, weight));
                }
                combination /= weights.len();
            }
            let graph = graph;
            for start in 0..graph.len() {
                let mut best = vec![None; graph.len()];
                enumerate_simple_paths(&graph, start, 0, &mut [false; 3], &mut best);
                assert_eq!(
                    weighted_distances(&graph, start, |edge| *edge),
                    Ok(best),
                    "graph {graph:?}, source {start}"
                );
            }
        }
    }
}
