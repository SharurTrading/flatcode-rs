//! Find the maximal induced subgraph whose vertices each have at least the requested number of neighbors.

/// Find the maximal induced subgraph whose vertices each have at least the requested number of neighbors.
///
/// Graph must be simple and undirected; output lists surviving node indexes in ascending order.
#[must_use]
pub fn undirected_k_core(
    vertices: usize,
    edges: &[(usize, usize)],
    minimum_degree: usize,
) -> Option<Vec<usize>> {
    let mut neighbors = Vec::new();
    neighbors.try_reserve_exact(vertices).ok()?;
    neighbors.resize(vertices, std::collections::BTreeSet::new());
    for &(a, b) in edges {
        if a == b || !neighbors.get_mut(a)?.insert(b) || !neighbors.get_mut(b)?.insert(a) {
            return None;
        }
    }
    let mut degree: Vec<_> = neighbors
        .iter()
        .map(std::collections::BTreeSet::len)
        .collect();
    let mut removed = vec![false; vertices];
    let mut queue = std::collections::VecDeque::new();
    for (node, &count) in degree.iter().enumerate() {
        if count < minimum_degree {
            removed[node] = true;
            queue.push_back(node);
        }
    }
    while let Some(node) = queue.pop_front() {
        for &neighbor in &neighbors[node] {
            if removed[neighbor] {
                continue;
            }
            degree[neighbor] = degree[neighbor].checked_sub(1)?;
            if degree[neighbor] < minimum_degree {
                removed[neighbor] = true;
                queue.push_back(neighbor);
            }
        }
    }
    Some(
        removed
            .into_iter()
            .enumerate()
            .filter_map(|(index, removed)| (!removed).then_some(index))
            .collect(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_unrepresentable_vertex_storage() {
        assert_eq!(undirected_k_core(usize::MAX, &[], 1), None);
    }

    #[test]
    fn peels_low_degree_vertices_and_cascades_removals() {
        assert_eq!(
            undirected_k_core(5, &[(0, 1), (1, 2), (2, 0), (2, 3), (3, 4)], 2),
            Some(vec![0, 1, 2])
        );
    }

    #[test]
    fn rejects_multigraph_and_handles_empty_core() {
        assert_eq!(
            [
                undirected_k_core(2, &[(0, 1), (1, 0)], 1),
                undirected_k_core(2, &[(0, 1)], 2)
            ],
            [None, Some(vec![])]
        );
    }
}
