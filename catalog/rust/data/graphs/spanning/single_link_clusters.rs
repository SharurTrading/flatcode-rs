//! Single-link clustering from weighted undirected links.

use crate::{
    disjoint_sets::DisjointSets,
    minimum_spanning_forest::{ForestError, minimum_spanning_forest},
};
use std::collections::BTreeMap;

/// Failure to form the requested number of clusters.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClusterError {
    /// The graph contains an invalid endpoint or unrepresentable cost.
    Forest(ForestError),
    /// The requested number is outside the possible range for the vertex count.
    InvalidCount,
    /// Existing disconnected components exceed the requested cluster count.
    Disconnected,
}

/// Partitions vertices into a requested number of single-link clusters.
///
/// Edges are undirected `(from, to, dissimilarity)` triples. Repeatedly joins
/// distinct clusters by their cheapest connecting edge, preferring earlier
/// input edges at equal weights. Returns sorted members and orders clusters
/// by their smallest member. Zero clusters is valid only for an empty graph.
/// Requires enough memory for the input-sized spanning forest and partition.
///
/// # Errors
/// Rejects impossible counts, invalid edges and graphs too disconnected for
/// the requested count.
pub fn single_link_clusters(
    vertices: usize,
    edges: &[(usize, usize, u64)],
    clusters: usize,
) -> Result<Vec<Vec<usize>>, ClusterError> {
    if clusters > vertices || (clusters == 0 && vertices != 0) {
        return Err(ClusterError::InvalidCount);
    }
    let forest = minimum_spanning_forest(vertices, edges).map_err(ClusterError::Forest)?;
    if forest.component_count > clusters {
        return Err(ClusterError::Disconnected);
    }

    let mut sets = DisjointSets::new(vertices);
    for index in forest
        .edge_indices
        .into_iter()
        .take(vertices.saturating_sub(clusters))
    {
        let (from, to, _) = edges[index];
        sets.merge(from, to)
            .map_err(|_| ClusterError::Forest(ForestError::InvalidEndpoint(index)))?;
    }

    let mut groups = BTreeMap::<_, Vec<_>>::new();
    for vertex in 0..vertices {
        let root = sets
            .representative(vertex)
            .map_err(|_| ClusterError::InvalidCount)?;
        groups.entry(root).or_default().push(vertex);
    }
    let mut groups: Vec<_> = groups.into_values().collect();
    groups.sort_unstable();
    Ok(groups)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_at_the_expensive_bridge_and_keeps_isolated_vertices() {
        let edges = [(1, 2, 9), (2, 3, 2), (0, 1, 1), (0, 3, 10)];
        assert_eq!(
            single_link_clusters(5, &edges, 3),
            Ok(vec![vec![0, 1], vec![2, 3], vec![4]])
        );
        assert_eq!(
            single_link_clusters(5, &edges, 2),
            Ok(vec![vec![0, 1, 2, 3], vec![4]])
        );
    }

    #[test]
    fn equal_cost_join_prefers_the_first_edge() {
        assert_eq!(
            single_link_clusters(3, &[(1, 2, 5), (0, 1, 5)], 2),
            Ok(vec![vec![0], vec![1, 2]])
        );
    }

    #[test]
    fn rejects_too_few_clusters_for_disconnected_vertices() {
        assert_eq!(
            single_link_clusters(3, &[(0, 1, 1)], 1),
            Err(ClusterError::Disconnected)
        );
    }

    #[test]
    fn rejects_counts_outside_the_vertex_range() {
        assert_eq!(
            single_link_clusters(2, &[], 0),
            Err(ClusterError::InvalidCount)
        );
        assert_eq!(
            single_link_clusters(2, &[], 3),
            Err(ClusterError::InvalidCount)
        );
    }

    #[test]
    fn validates_edges_even_if_no_merges_are_required() {
        assert_eq!(
            single_link_clusters(2, &[(0, 2, 1)], 2),
            Err(ClusterError::Forest(ForestError::InvalidEndpoint(0)))
        );
    }

    #[test]
    fn empty_graph_and_singleton_partition_have_no_merges() {
        assert_eq!(single_link_clusters(0, &[], 0), Ok(vec![]));
        assert_eq!(single_link_clusters(2, &[], 2), Ok(vec![vec![0], vec![1]]));
    }
}
