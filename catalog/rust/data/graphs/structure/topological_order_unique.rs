//! Find a deterministic topological ordering and identify whether the ordering is unique.

use std::{cmp::Reverse, collections::BinaryHeap};

/// Invalid graph input or unavailable topological-sort storage.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TopologicalError {
    /// An edge endpoint is outside the declared vertex range.
    Vertex,
    /// Working storage cannot be reserved or an indegree cannot be represented.
    Capacity,
}

/// Find a deterministic topological ordering and identify whether the ordering is unique.
///
/// Directed edges point from predecessor to successor; duplicate edges are allowed.
/// A cyclic graph produces `Ok(None)`.
///
/// # Errors
/// Reports invalid endpoints or unavailable working storage.
pub fn topological_order_unique(
    vertices: usize,
    edges: &[(usize, usize)],
) -> Result<Option<(Vec<usize>, bool)>, TopologicalError> {
    if edges.iter().any(|&(a, b)| a >= vertices || b >= vertices) {
        return Err(TopologicalError::Vertex);
    }
    let capacity = |_| TopologicalError::Capacity;
    let mut successors = Vec::new();
    successors.try_reserve_exact(vertices).map_err(capacity)?;
    successors.resize(vertices, Vec::new());
    let mut incoming = Vec::new();
    incoming.try_reserve_exact(vertices).map_err(capacity)?;
    incoming.resize(vertices, 0_usize);
    for &(a, b) in edges {
        successors[a].try_reserve(1).map_err(capacity)?;
        successors[a].push(b);
        incoming[b] = incoming[b]
            .checked_add(1)
            .ok_or(TopologicalError::Capacity)?;
    }
    let mut ready = BinaryHeap::new();
    ready.try_reserve_exact(vertices).map_err(capacity)?;
    ready.extend(
        incoming
            .iter()
            .enumerate()
            .filter_map(|(index, &degree)| (degree == 0).then_some(Reverse(index))),
    );
    let mut order = Vec::new();
    order.try_reserve_exact(vertices).map_err(capacity)?;
    let mut unique = true;
    while let Some(Reverse(vertex)) = ready.pop() {
        unique &= ready.is_empty();
        order.push(vertex);
        for &next in &successors[vertex] {
            incoming[next] = incoming[next]
                .checked_sub(1)
                .ok_or(TopologicalError::Capacity)?;
            if incoming[next] == 0 {
                ready.push(Reverse(next));
            }
        }
    }
    Ok((order.len() == vertices).then_some((order, unique)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn distinguishes_cyclic_graph_from_invalid_endpoint() {
        assert_eq!(
            topological_order_unique(1, &[(0, 1)]),
            Err(TopologicalError::Vertex)
        );
        assert_eq!(topological_order_unique(1, &[(0, 0)]), Ok(None));
    }

    #[test]
    fn rejects_unrepresentable_vertex_storage() {
        assert_eq!(
            topological_order_unique(usize::MAX, &[]),
            Err(TopologicalError::Capacity)
        );
    }

    #[test]
    fn recognizes_unique_chain() {
        assert_eq!(
            topological_order_unique(3, &[(0, 1), (1, 2)]),
            Ok(Some((vec![0, 1, 2], true)))
        );
    }

    #[test]
    fn recognizes_alternatives() {
        assert_eq!(
            topological_order_unique(3, &[(0, 2), (1, 2)]),
            Ok(Some((vec![0, 1, 2], false)))
        );
    }

    #[test]
    fn rejects_cycle() {
        assert_eq!(topological_order_unique(2, &[(0, 1), (1, 0)]), Ok(None));
    }
}
