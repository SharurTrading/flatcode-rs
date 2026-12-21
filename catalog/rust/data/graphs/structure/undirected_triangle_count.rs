//! Count distinct three-vertex triangles in a simple undirected graph.

/// Count distinct three-vertex triangles in a simple undirected graph.
///
/// Rejects self-loops and repeated undirected edges.
#[must_use]
pub fn undirected_triangle_count(vertices: usize, edges: &[(usize, usize)]) -> Option<u128> {
    use std::collections::{BTreeMap, BTreeSet};

    let mut neighbors = BTreeMap::<usize, BTreeSet<usize>>::new();
    for &(a, b) in edges {
        if a >= vertices
            || b >= vertices
            || a == b
            || !neighbors.entry(a).or_default().insert(b)
            || !neighbors.entry(b).or_default().insert(a)
        {
            return None;
        }
    }
    let mut triangles = 0_u128;
    for (&a, adjacent) in &neighbors {
        for &b in adjacent.range((std::ops::Bound::Excluded(a), std::ops::Bound::Unbounded)) {
            for &c in adjacent.intersection(&neighbors[&b]) {
                if c > b {
                    triangles = triangles.checked_add(1)?;
                }
            }
        }
    }
    Some(triangles)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ignores_large_isolated_vertex_range() {
        let last = usize::MAX.saturating_sub(1);
        assert_eq!(
            undirected_triangle_count(usize::MAX, &[(0, 1), (1, last), (0, last)]),
            Some(1)
        );
    }

    #[test]
    fn counts_each_triangle_once() {
        assert_eq!(
            undirected_triangle_count(4, &[(0, 1), (0, 2), (1, 2), (0, 3), (1, 3)]),
            Some(2)
        );
    }

    #[test]
    fn rejects_duplicate_undirected_edge() {
        assert_eq!(undirected_triangle_count(2, &[(0, 1), (1, 0)]), None);
    }
}
