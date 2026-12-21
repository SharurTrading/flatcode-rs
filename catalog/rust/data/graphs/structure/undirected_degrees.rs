//! Count incident edges of every vertex in an undirected multigraph.

/// Count incident edges of every vertex in an undirected multigraph.
///
/// Parallel edges count separately and a self-loop contributes two to its vertex degree.
#[must_use]
pub fn undirected_degrees(vertices: usize, edges: &[(usize, usize)]) -> Option<Vec<usize>> {
    let mut degrees = Vec::new();
    degrees.try_reserve_exact(vertices).ok()?;
    degrees.resize(vertices, 0_usize);
    for &(a, b) in edges {
        let degree = degrees.get_mut(a)?;
        *degree = degree.checked_add(1)?;
        let degree = degrees.get_mut(b)?;
        *degree = degree.checked_add(1)?;
    }
    Some(degrees)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_unrepresentable_vertex_storage() {
        assert_eq!(undirected_degrees(usize::MAX, &[]), None);
    }

    #[test]
    fn counts_parallel_edges_and_loops() {
        assert_eq!(
            undirected_degrees(3, &[(0, 1), (0, 1), (1, 1)]),
            Some(vec![2, 4, 0])
        );
    }

    #[test]
    fn rejects_unknown_vertex() {
        assert_eq!(undirected_degrees(2, &[(0, 2)]), None);
    }
}
