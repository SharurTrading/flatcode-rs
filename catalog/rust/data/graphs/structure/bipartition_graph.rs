//! Partition an undirected graph into two colors so every edge connects opposite colors.

/// Invalid graph input or unavailable coloring storage.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BipartitionError {
    /// An edge endpoint is outside the declared vertex range.
    Vertex,
    /// Working storage cannot be reserved.
    Capacity,
}

/// Partition an undirected graph into two colors so every edge connects opposite colors.
///
/// Vertices use zero-based indexes. An odd cycle produces `Ok(None)`.
///
/// # Errors
/// Reports invalid endpoints or unavailable working storage.
pub fn bipartition_graph(
    vertices: usize,
    edges: &[(usize, usize)],
) -> Result<Option<Vec<bool>>, BipartitionError> {
    if edges.iter().any(|&(a, b)| a >= vertices || b >= vertices) {
        return Err(BipartitionError::Vertex);
    }
    let capacity = |_| BipartitionError::Capacity;
    let mut neighbors = Vec::new();
    neighbors.try_reserve_exact(vertices).map_err(capacity)?;
    neighbors.resize(vertices, Vec::new());
    for &(a, b) in edges {
        neighbors[a].try_reserve(1).map_err(capacity)?;
        neighbors[a].push(b);
        neighbors[b].try_reserve(1).map_err(capacity)?;
        neighbors[b].push(a);
    }
    let mut colors = Vec::new();
    colors.try_reserve_exact(vertices).map_err(capacity)?;
    colors.resize(vertices, false);
    let mut seen = Vec::new();
    seen.try_reserve_exact(vertices).map_err(capacity)?;
    seen.resize(vertices, false);
    let mut pending = std::collections::VecDeque::new();
    pending.try_reserve_exact(vertices).map_err(capacity)?;
    for root in 0..vertices {
        if seen[root] {
            continue;
        }
        seen[root] = true;
        pending.push_back(root);
        while let Some(vertex) = pending.pop_front() {
            let opposite = !colors[vertex];
            for &neighbor in &neighbors[vertex] {
                if seen[neighbor] {
                    if colors[neighbor] != opposite {
                        return Ok(None);
                    }
                } else {
                    seen[neighbor] = true;
                    colors[neighbor] = opposite;
                    pending.push_back(neighbor);
                }
            }
        }
    }
    Ok(Some(colors))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_invalid_endpoint_before_searching_for_odd_cycle() {
        assert_eq!(
            bipartition_graph(2, &[(0, 0), (1, 2)]),
            Err(BipartitionError::Vertex)
        );
        assert_eq!(bipartition_graph(1, &[(0, 0)]), Ok(None));
    }

    #[test]
    fn rejects_unrepresentable_vertex_storage() {
        assert_eq!(
            bipartition_graph(usize::MAX, &[]),
            Err(BipartitionError::Capacity)
        );
    }

    #[test]
    fn colors_disconnected_components() {
        assert_eq!(
            bipartition_graph(5, &[(0, 1), (2, 3)]),
            Ok(Some(vec![false, true, false, true, false]))
        );
    }

    #[test]
    fn rejects_odd_cycle_and_invalid_edges() {
        assert_eq!(
            [
                bipartition_graph(3, &[(0, 1), (1, 2), (2, 0)]),
                bipartition_graph(1, &[(0, 1)])
            ],
            [Ok(None), Err(BipartitionError::Vertex)]
        );
    }
}
