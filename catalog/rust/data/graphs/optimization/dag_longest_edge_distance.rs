//! Calculate maximum signed edge-weight sums from a source to every reachable vertex in an acyclic graph.

/// Calculate maximum signed edge-weight sums from a source to every reachable vertex in an acyclic graph.
///
/// Negative edge weights are allowed; cycles and out-of-range vertices invalidate the result.
#[must_use]
pub fn dag_longest_edge_distance(
    vertices: usize,
    edges: &[(usize, usize, i64)],
    source: usize,
) -> Option<Vec<Option<i128>>> {
    if source >= vertices {
        return None;
    }
    let plain: Vec<_> = edges.iter().map(|&(a, b, _)| (a, b)).collect();
    let (order, _) =
        crate::topological_order_unique::topological_order_unique(vertices, &plain).ok()??;
    let mut outgoing = Vec::new();
    outgoing.try_reserve_exact(vertices).ok()?;
    outgoing.resize(vertices, Vec::new());
    for &(a, b, weight) in edges {
        outgoing.get_mut(a)?.push((b, weight));
    }
    let mut distances = vec![None; vertices];
    distances[source] = Some(0_i128);
    for vertex in order {
        let Some(distance) = distances[vertex] else {
            continue;
        };
        for &(next, weight) in &outgoing[vertex] {
            let candidate = distance.checked_add(i128::from(weight))?;
            if distances[next].is_none_or(|prior| candidate > prior) {
                distances[next] = Some(candidate);
            }
        }
    }
    Some(distances)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn selects_greatest_weighted_path() {
        assert_eq!(
            dag_longest_edge_distance(4, &[(0, 1, 3), (0, 2, 2), (1, 2, 4)], 0),
            Some(vec![Some(0), Some(3), Some(7), None])
        );
    }

    #[test]
    fn allows_negative_distance_and_rejects_cycles() {
        assert_eq!(
            [
                dag_longest_edge_distance(2, &[(0, 1, -5)], 0),
                dag_longest_edge_distance(2, &[(0, 1, 2), (1, 0, 3)], 0)
            ],
            [Some(vec![Some(0), Some(-5)]), None]
        );
    }
}
