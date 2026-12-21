//! Find vertices whose deletion increases the number of connected undirected components.

/// Find vertices whose deletion increases the number of connected undirected components.
///
/// Edges can repeat and loops are allowed; caller bounds repeated component scans.
#[must_use]
pub fn articulation_vertices(
    vertices: usize,
    edges: &[(usize, usize)],
    scan_limit: usize,
) -> Option<Vec<usize>> {
    let scan_size = vertices.checked_add(edges.len().checked_mul(2)?)?;
    if vertices.checked_add(1)?.checked_mul(scan_size)? > scan_limit {
        return None;
    }
    let mut adjacency = Vec::new();
    adjacency.try_reserve_exact(vertices).ok()?;
    adjacency.resize(vertices, Vec::new());
    for &(a, b) in edges {
        adjacency.get_mut(a)?.push(b);
        adjacency.get_mut(b)?.push(a);
    }
    let components = |removed: Option<usize>| {
        let mut seen = vec![false; vertices];
        if let Some(node) = removed {
            seen[node] = true;
        }
        let mut count = 0_usize;
        for node in 0..vertices {
            if seen[node] {
                continue;
            }
            count = count.saturating_add(1);
            let mut stack = vec![node];
            seen[node] = true;
            while let Some(current) = stack.pop() {
                for &next in &adjacency[current] {
                    if !seen[next] {
                        seen[next] = true;
                        stack.push(next);
                    }
                }
            }
        }
        count
    };
    let baseline = components(None);
    Some(
        (0..vertices)
            .filter(|&vertex| components(Some(vertex)) > baseline)
            .collect(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identifies_cut_vertex_but_not_leaf() {
        assert_eq!(
            articulation_vertices(4, &[(0, 1), (1, 2), (2, 0), (2, 3)], 60),
            Some(vec![2])
        );
    }

    #[test]
    fn handles_disconnected_graph_and_isolated_vertices() {
        assert_eq!(
            articulation_vertices(4, &[(0, 1), (1, 2)], 40),
            Some(vec![1])
        );
    }

    #[test]
    fn enforces_scan_budget() {
        assert_eq!(articulation_vertices(4, &[(0, 1)], 10), None);
    }
}
