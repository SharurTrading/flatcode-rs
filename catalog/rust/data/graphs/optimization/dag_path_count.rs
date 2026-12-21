//! Count directed paths from source to target in a validated acyclic graph.

/// Count directed paths from source to target in a validated acyclic graph.
///
/// Parallel directed edges count as separate path choices; a zero-edge path exists from a node to itself.
#[must_use]
pub fn dag_path_count(
    vertices: usize,
    edges: &[(usize, usize)],
    source: usize,
    target: usize,
) -> Option<u128> {
    if source >= vertices || target >= vertices {
        return None;
    }
    let (order, _) =
        crate::topological_order_unique::topological_order_unique(vertices, edges).ok()??;
    let mut successors = Vec::new();
    successors.try_reserve_exact(vertices).ok()?;
    successors.resize(vertices, Vec::new());
    for &(from, to) in edges {
        successors.get_mut(from)?.push(to);
    }
    let mut reachable = vec![false; vertices];
    reachable[source] = true;
    for &vertex in &order {
        if reachable[vertex] {
            for &next in &successors[vertex] {
                reachable[next] = true;
            }
        }
    }
    let mut counts = vec![0_u128; vertices];
    counts[target] = 1;
    for vertex in order.into_iter().rev() {
        if reachable[vertex] && vertex != target {
            for &next in &successors[vertex] {
                counts[vertex] = counts[vertex].checked_add(counts[next])?;
            }
        }
    }
    Some(counts[source])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ignores_overflow_in_paths_unrelated_to_requested_target() {
        let mut edges = vec![(0, 1)];
        for vertex in 2_usize..130 {
            edges.extend([(vertex.saturating_sub(1), vertex); 2]);
        }
        assert_eq!(dag_path_count(131, &edges, 0, 130), Some(0));
        assert_eq!(dag_path_count(131, &edges, 0, 1), Some(1));
        assert_eq!(dag_path_count(131, &edges, 0, 129), None);
    }

    #[test]
    fn counts_distinct_paths_and_parallel_edges() {
        assert_eq!(
            dag_path_count(4, &[(0, 1), (0, 1), (0, 2), (1, 3), (2, 3)], 0, 3),
            Some(3)
        );
    }

    #[test]
    fn distinguishes_unreachable_target_from_invalid_graph() {
        assert_eq!(
            [
                dag_path_count(3, &[(0, 1)], 0, 2),
                dag_path_count(2, &[(0, 1), (1, 0)], 0, 1)
            ],
            [Some(0), None]
        );
    }
}
