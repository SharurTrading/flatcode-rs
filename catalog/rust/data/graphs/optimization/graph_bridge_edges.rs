//! Identify undirected edge occurrences whose removal disconnects their own endpoints.

/// Identify undirected edge occurrences whose removal disconnects their own endpoints.
///
/// Self-loops and parallel edges are accepted; caller bounds the product of edge count and adjacency scan size.
#[must_use]
pub fn graph_bridge_edges(
    vertices: usize,
    edges: &[(usize, usize)],
    scan_limit: usize,
) -> Option<Vec<usize>> {
    if edges.is_empty() {
        return Some(Vec::new());
    }
    let scan_size = vertices.checked_add(edges.len().checked_mul(2)?)?;
    if edges.len().checked_mul(scan_size)? > scan_limit {
        return None;
    }
    let mut adjacency = Vec::new();
    adjacency.try_reserve_exact(vertices).ok()?;
    adjacency.resize(vertices, Vec::new());
    for (index, &(a, b)) in edges.iter().enumerate() {
        adjacency.get_mut(a)?.push((b, index));
        adjacency.get_mut(b)?.push((a, index));
    }
    let mut bridges = Vec::new();
    for (removed, &(start, target)) in edges.iter().enumerate() {
        if start == target {
            continue;
        }
        let mut seen = vec![false; vertices];
        let mut stack = vec![start];
        seen[start] = true;
        while let Some(vertex) = stack.pop() {
            if vertex == target {
                break;
            }
            for &(next, index) in &adjacency[vertex] {
                if index != removed && !seen[next] {
                    seen[next] = true;
                    stack.push(next);
                }
            }
        }
        if !seen[target] {
            bridges.push(removed);
        }
    }
    Some(bridges)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_graph_has_no_bridges_at_any_vertex_count() {
        assert_eq!(graph_bridge_edges(usize::MAX, &[], 0), Some(vec![]));
    }

    #[test]
    fn identifies_bridge_outside_cycle() {
        assert_eq!(
            graph_bridge_edges(4, &[(0, 1), (1, 2), (2, 0), (2, 3)], 48),
            Some(vec![3])
        );
    }

    #[test]
    fn parallel_edges_are_not_bridges() {
        assert_eq!(graph_bridge_edges(2, &[(0, 1), (1, 0)], 12), Some(vec![]));
    }

    #[test]
    fn rejects_scan_budget() {
        assert_eq!(graph_bridge_edges(4, &[(0, 1), (1, 2)], 15), None);
    }
}
