//! Count incoming and outgoing arcs per vertex in a directed multigraph.

/// Count incoming and outgoing arcs per vertex in a directed multigraph.
///
/// Returns (incoming, outgoing) counts; loops contribute to both counts.
#[must_use]
pub fn directed_edge_degrees(
    vertices: usize,
    edges: &[(usize, usize)],
) -> Option<Vec<(usize, usize)>> {
    let mut degrees = Vec::new();
    degrees.try_reserve_exact(vertices).ok()?;
    degrees.resize(vertices, (0_usize, 0_usize));
    for &(from, to) in edges {
        let (_, outgoing) = degrees.get_mut(from)?;
        *outgoing = outgoing.checked_add(1)?;
        let (incoming, _) = degrees.get_mut(to)?;
        *incoming = incoming.checked_add(1)?;
    }
    Some(degrees)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_unrepresentable_vertex_storage() {
        assert_eq!(directed_edge_degrees(usize::MAX, &[]), None);
    }

    #[test]
    fn tracks_arc_direction() {
        assert_eq!(
            directed_edge_degrees(3, &[(0, 1), (1, 1), (0, 2)]),
            Some(vec![(0, 2), (2, 1), (1, 0)])
        );
    }

    #[test]
    fn rejects_unknown_endpoint() {
        assert_eq!(directed_edge_degrees(2, &[(2, 0)]), None);
    }
}
