//! Find a deterministic walk consuming every edge of an undirected multigraph exactly once.

/// Invalid graph input or unavailable traversal storage.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TrailError {
    /// An edge endpoint is outside the declared vertex range.
    Vertex,
    /// Working storage cannot be reserved.
    Capacity,
}

/// Find a deterministic walk consuming every edge of an undirected multigraph exactly once.
///
/// Loops and parallel edges are allowed; an empty edge collection gives an empty trail.
/// A valid graph without such a trail produces `Ok(None)`.
///
/// # Errors
/// Reports invalid endpoints or unavailable working storage.
pub fn euler_undirected_trail(
    vertices: usize,
    edges: &[(usize, usize)],
) -> Result<Option<Vec<usize>>, TrailError> {
    let Some(&(first, _)) = edges.first() else {
        return Ok(Some(Vec::new()));
    };
    if edges.iter().any(|&(a, b)| a >= vertices || b >= vertices) {
        return Err(TrailError::Vertex);
    }
    let capacity = |_| TrailError::Capacity;
    let mut adjacent = Vec::new();
    adjacent.try_reserve_exact(vertices).map_err(capacity)?;
    adjacent.resize(vertices, Vec::new());
    for (index, &(a, b)) in edges.iter().enumerate() {
        adjacent[a].try_reserve(1).map_err(capacity)?;
        adjacent[a].push((b, index));
        adjacent[b].try_reserve(1).map_err(capacity)?;
        adjacent[b].push((a, index));
    }
    let mut odd = adjacent
        .iter()
        .enumerate()
        .filter_map(|(index, row)| (row.len() % 2 != 0).then_some(index));
    let start = match odd.next() {
        Some(vertex) if odd.next().is_some() && odd.next().is_none() => vertex,
        Some(_) => return Ok(None),
        None => edges
            .iter()
            .fold(first, |lowest, &(a, b)| lowest.min(a).min(b)),
    };
    let path_len = edges.len().checked_add(1).ok_or(TrailError::Capacity)?;
    let mut used = Vec::new();
    used.try_reserve_exact(edges.len()).map_err(capacity)?;
    used.resize(edges.len(), false);
    let mut stack = Vec::new();
    stack.try_reserve_exact(path_len).map_err(capacity)?;
    stack.push(start);
    let mut trail = Vec::new();
    trail.try_reserve_exact(path_len).map_err(capacity)?;
    while let Some(&vertex) = stack.last() {
        if let Some((next, edge)) = adjacent[vertex].pop() {
            if !used[edge] {
                used[edge] = true;
                stack.push(next);
            }
        } else if let Some(vertex) = stack.pop() {
            trail.push(vertex);
        }
    }
    if used.contains(&false) {
        return Ok(None);
    }
    trail.reverse();
    Ok(Some(trail))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn distinguishes_missing_trail_from_invalid_inputs() {
        assert_eq!(
            euler_undirected_trail(4, &[(0, 1), (0, 2), (0, 3)]),
            Ok(None)
        );
        assert_eq!(
            euler_undirected_trail(3, &[(0, 3)]),
            Err(TrailError::Vertex)
        );
        assert_eq!(
            euler_undirected_trail(usize::MAX, &[(0, 1)]),
            Err(TrailError::Capacity)
        );
    }

    #[test]
    fn empty_trail_does_not_allocate_for_isolated_vertices() {
        assert_eq!(euler_undirected_trail(usize::MAX, &[]), Ok(Some(vec![])));
    }

    #[test]
    fn consumes_all_edges_of_open_trail() {
        assert_eq!(
            euler_undirected_trail(4, &[(0, 1), (1, 2), (2, 0), (0, 3)]),
            Ok(Some(vec![0, 2, 1, 0, 3]))
        );
    }

    #[test]
    fn rejects_disconnected_nonempty_components() {
        assert_eq!(euler_undirected_trail(4, &[(0, 1), (2, 3)]), Ok(None));
    }

    #[test]
    fn supports_parallel_edges() {
        assert_eq!(
            euler_undirected_trail(2, &[(0, 1), (0, 1)]),
            Ok(Some(vec![0, 1, 0]))
        );
    }
}
