//! Minimum-weight undirected spanning forest.

use crate::disjoint_sets::DisjointSets;

/// An invalid edge or unrepresentable forest cost.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ForestError {
    /// An endpoint is outside the vertex range, identified by its input edge index.
    InvalidEndpoint(usize),
    /// The sum of selected weights exceeds `u128`.
    WeightOverflow,
}

/// A selected spanning forest, including isolated vertices in its component count.
#[derive(Debug, PartialEq, Eq)]
pub struct SpanningForest {
    /// Original edge indices, in increasing (weight, input index) order.
    pub edge_indices: Vec<usize>,
    /// Number of connected components, including isolated vertices.
    pub component_count: usize,
    /// Exact sum of selected weights.
    pub total_weight: u128,
}

/// Selects a least-total-weight spanning tree in each connected component.
///
/// Edges are undirected `(from, to, weight)` triples over `0..vertices`.
/// Self-loops are never selected and parallel edges compete by weight.
/// Equal weights prefer earlier input edges.
/// The caller must provide memory proportional to vertices and edges.
///
/// # Errors
/// Reports an edge with an out-of-range endpoint, even if it could not be selected,
/// or an overflowing sum of selected weights.
pub fn minimum_spanning_forest(
    vertices: usize,
    edges: &[(usize, usize, u64)],
) -> Result<SpanningForest, ForestError> {
    let mut order: Vec<_> = (0..edges.len()).collect();
    order.sort_unstable_by_key(|&index| (edges[index].2, index));
    let order = order;
    let mut sets = DisjointSets::new(vertices);
    let mut edge_indices = Vec::new();
    let mut total_weight = 0_u128;
    for index in order {
        let (from, to, weight) = edges[index];
        if sets
            .merge(from, to)
            .map_err(|_| ForestError::InvalidEndpoint(index))?
        {
            edge_indices.push(index);
            total_weight = total_weight
                .checked_add(u128::from(weight))
                .ok_or(ForestError::WeightOverflow)?;
        }
    }
    Ok(SpanningForest {
        edge_indices,
        component_count: sets.component_count(),
        total_weight,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chooses_cheaper_parallel_edges_and_excludes_cycles_and_loops() {
        let edges = [(0, 0, 0), (0, 1, 9), (0, 1, 2), (1, 2, 3), (0, 2, 4)];
        assert_eq!(
            minimum_spanning_forest(4, &edges),
            Ok(SpanningForest {
                edge_indices: vec![2, 3],
                component_count: 2,
                total_weight: 5,
            })
        );
    }

    #[test]
    fn equal_weights_prefer_input_order_and_maximum_weights_are_exact() {
        let edges = [(1, 2, u64::MAX), (0, 2, u64::MAX), (0, 1, u64::MAX)];
        assert_eq!(
            minimum_spanning_forest(3, &edges),
            Ok(SpanningForest {
                edge_indices: vec![0, 1],
                component_count: 1,
                total_weight: u128::from(u64::MAX).saturating_mul(2),
            })
        );
    }

    #[test]
    fn rejects_an_invalid_edge_after_choosing_a_complete_tree() {
        assert_eq!(
            minimum_spanning_forest(2, &[(0, 1, 1), (2, 2, 10)]),
            Err(ForestError::InvalidEndpoint(1))
        );
    }

    #[test]
    fn empty_forest_keeps_all_isolated_vertices() {
        assert_eq!(
            minimum_spanning_forest(3, &[]),
            Ok(SpanningForest {
                edge_indices: vec![],
                component_count: 3,
                total_weight: 0,
            })
        );
        assert_eq!(
            minimum_spanning_forest(0, &[]).map(|forest| forest.component_count),
            Ok(0)
        );
    }

    #[test]
    fn matches_exhaustive_two_edge_trees_on_weighted_triangles() {
        for a in 0..=3_u64 {
            for b in 0..=3_u64 {
                for c in 0..=3_u64 {
                    let edges = [(0, 1, a), (0, 2, b), (1, 2, c)];
                    let expected = [
                        a.saturating_add(b),
                        a.saturating_add(c),
                        b.saturating_add(c),
                    ]
                    .into_iter()
                    .min()
                    .map(u128::from)
                    .expect("three candidate trees");
                    let forest = minimum_spanning_forest(3, &edges).expect("valid triangle");
                    assert_eq!(forest.total_weight, expected);
                    assert_eq!(forest.edge_indices.len(), 2);
                    assert_ne!(forest.edge_indices[0], forest.edge_indices[1]);
                    assert_eq!(forest.component_count, 1);
                }
            }
        }
    }
}
