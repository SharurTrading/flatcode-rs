//! Compute shortest directed path distances with signed edge weights.

/// Invalid endpoint, distance arithmetic, or reachable negative cycle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PathError {
    /// Source or edge endpoint is out of range.
    Vertex,
    /// A path distance exceeds the representable range.
    Overflow,
    /// Distance table cannot be reserved.
    Capacity,
    /// A negative-weight cycle is reachable from the source.
    NegativeCycle,
}

/// Compute signed shortest distances using Bellman-Ford.
///
/// # Errors
/// Rejects invalid endpoints, overflowing distances, unallocatable distance storage and reachable negative cycles.
pub fn shortest_signed_distances(
    vertices: usize,
    edges: &[(usize, usize, i64)],
    source: usize,
) -> Result<Vec<Option<i128>>, PathError> {
    if source >= vertices
        || edges
            .iter()
            .any(|&(a, b, _)| a >= vertices || b >= vertices)
    {
        return Err(PathError::Vertex);
    }
    let mut distances = Vec::new();
    distances
        .try_reserve_exact(vertices)
        .map_err(|_| PathError::Capacity)?;
    distances.resize(vertices, None);
    distances[source] = Some(0_i128);
    for _ in 1..vertices {
        let mut changed = false;
        for &(from, to, weight) in edges {
            if let Some(distance) = distances[from] {
                let candidate = distance
                    .checked_add(i128::from(weight))
                    .ok_or(PathError::Overflow)?;
                if distances[to].is_none_or(|prior| candidate < prior) {
                    distances[to] = Some(candidate);
                    changed = true;
                }
            }
        }
        if !changed {
            break;
        }
    }
    for &(from, to, weight) in edges {
        if let Some(distance) = distances[from] {
            let candidate = distance
                .checked_add(i128::from(weight))
                .ok_or(PathError::Overflow)?;
            if distances[to].is_none_or(|prior| candidate < prior) {
                return Err(PathError::NegativeCycle);
            }
        }
    }
    Ok(distances)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_unrepresentable_distance_storage() {
        assert_eq!(
            shortest_signed_distances(usize::MAX, &[], 0),
            Err(PathError::Capacity)
        );
    }

    #[test]
    fn supports_negative_edges_without_negative_cycle() {
        assert_eq!(
            shortest_signed_distances(4, &[(0, 1, 4), (0, 2, 2), (1, 2, -5)], 0),
            Ok(vec![Some(0), Some(4), Some(-1), None])
        );
    }

    #[test]
    fn rejects_reachable_negative_cycle() {
        assert_eq!(
            shortest_signed_distances(3, &[(0, 1, 2), (1, 2, -4), (2, 1, 1)], 0),
            Err(PathError::NegativeCycle)
        );
    }

    #[test]
    fn ignores_unreachable_negative_cycle() {
        assert_eq!(
            shortest_signed_distances(3, &[(1, 2, -4), (2, 1, 1)], 0),
            Ok(vec![Some(0), None, None])
        );
    }
}
