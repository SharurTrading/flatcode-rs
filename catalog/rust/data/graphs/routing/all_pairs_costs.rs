//! Minimum directed path costs for every vertex pair.

/// Failure to compute a consistent distance matrix.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PairCostError {
    /// An edge references a vertex outside the adjacency list.
    InvalidEdge {
        /// Source vertex.
        from: usize,
        /// Invalid destination.
        to: usize,
    },
    /// A negative-cost cycle permits indefinitely decreasing path costs.
    NegativeCycle,
    /// Path cost exceeds the signed 128-bit range.
    Overflow,
}

/// Computes a matrix of minimum directed path costs with Floyd-Warshall.
///
/// Each row of adjacency contains `(destination, signed cost)` pairs.
/// Distances to unreachable vertices are None and diagonal distances are zero.
/// Self-loops and parallel edges participate. A negative cycle anywhere
/// invalidates the entire result. Requires memory for a square matrix of
/// vertex count and cubic work in that count.
///
/// # Errors
/// Reports malformed edge endpoints, negative cycles, or cost overflow.
pub fn all_pairs_costs(
    adjacency: &[Vec<(usize, i64)>],
) -> Result<Vec<Vec<Option<i128>>>, PairCostError> {
    let vertices = adjacency.len();
    let mut distances = vec![vec![None; vertices]; vertices];
    for (from, edges) in adjacency.iter().enumerate() {
        distances[from][from] = Some(0);
        for &(to, cost) in edges {
            let cost = i128::from(cost);
            let current = distances[from]
                .get_mut(to)
                .ok_or(PairCostError::InvalidEdge { from, to })?;
            if current.is_none_or(|best| cost < best) {
                *current = Some(cost);
            }
        }
    }

    for via in 0..vertices {
        for from in 0..vertices {
            let Some(to_via) = distances[from][via] else {
                continue;
            };
            for to in 0..vertices {
                let Some(from_via) = distances[via][to] else {
                    continue;
                };
                let candidate = to_via
                    .checked_add(from_via)
                    .ok_or(PairCostError::Overflow)?;
                let current = &mut distances[from][to];
                if current.is_none_or(|best| candidate < best) {
                    *current = Some(candidate);
                }
            }
        }
        if (0..vertices).any(|vertex| distances[vertex][vertex].is_some_and(|cost| cost < 0)) {
            return Err(PairCostError::NegativeCycle);
        }
    }
    Ok(distances)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn takes_signed_detours_and_cheapest_parallel_edges() {
        let graph = [vec![(1, 7), (1, 4), (2, 5)], vec![(2, -6)], vec![], vec![]];
        assert_eq!(
            all_pairs_costs(&graph),
            Ok(vec![
                vec![Some(0), Some(4), Some(-2), None],
                vec![None, Some(0), Some(-6), None],
                vec![None, None, Some(0), None],
                vec![None, None, None, Some(0)],
            ])
        );
    }

    #[test]
    fn rejects_negative_cycles_in_disconnected_components() {
        let graph = [vec![], vec![(2, 2)], vec![(1, -3)]];
        assert_eq!(all_pairs_costs(&graph), Err(PairCostError::NegativeCycle));
        assert_eq!(
            all_pairs_costs(&[vec![(0, -1)]]),
            Err(PairCostError::NegativeCycle)
        );
    }

    #[test]
    fn zero_cost_cycles_are_valid() {
        assert_eq!(
            all_pairs_costs(&[vec![(1, -2)], vec![(0, 2)]]),
            Ok(vec![vec![Some(0), Some(-2)], vec![Some(2), Some(0)]])
        );
    }

    #[test]
    fn rejects_an_edge_outside_the_vertex_range() {
        assert_eq!(
            all_pairs_costs(&[vec![], vec![(2, 4)]]),
            Err(PairCostError::InvalidEdge { from: 1, to: 2 })
        );
    }

    #[test]
    fn extreme_signed_weights_are_accumulated_in_a_wider_type() {
        assert_eq!(
            all_pairs_costs(&[vec![(1, i64::MIN)], vec![(2, i64::MIN)], vec![]])
                .map(|distances| distances[0][2]),
            Ok(Some(i128::from(i64::MIN).saturating_mul(2)))
        );
    }

    #[test]
    fn empty_graph_has_an_empty_matrix() {
        assert_eq!(all_pairs_costs(&[]), Ok(vec![]));
    }

    #[test]
    fn compares_all_pairs_against_enumerated_paths_on_signed_triangles_without_cycles() {
        for a in -2..=2_i64 {
            for b in -2..=2_i64 {
                for c in -2..=2_i64 {
                    let graph = [vec![(1, a), (2, b)], vec![(2, c)], vec![]];
                    assert_eq!(
                        all_pairs_costs(&graph),
                        Ok(vec![
                            vec![
                                Some(0),
                                Some(i128::from(a)),
                                Some(i128::from(b.min(a.saturating_add(c))))
                            ],
                            vec![None, Some(0), Some(i128::from(c))],
                            vec![None, None, Some(0)],
                        ])
                    );
                }
            }
        }
    }
}
