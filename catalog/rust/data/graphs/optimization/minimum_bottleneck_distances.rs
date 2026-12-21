//! Find paths minimizing the largest edge weight encountered from one source.

/// Find paths minimizing the largest edge weight encountered from one source.
///
/// Edges are directed and use nonnegative costs; source path has bottleneck zero; unreachable distances are absent.
#[must_use]
pub fn minimum_bottleneck_distances(
    vertices: usize,
    edges: &[(usize, usize, u64)],
    source: usize,
) -> Option<Vec<Option<u64>>> {
    use std::{cmp::Reverse, collections::BinaryHeap};
    let mut neighbors = Vec::new();
    neighbors.try_reserve_exact(vertices).ok()?;
    neighbors.resize(vertices, Vec::new());
    for &(from, to, cost) in edges {
        if to >= vertices {
            return None;
        }
        neighbors.get_mut(from)?.push((to, cost));
    }
    let mut best = vec![None; vertices];
    *best.get_mut(source)? = Some(0);
    let mut queue = BinaryHeap::from([Reverse((0_u64, source))]);
    while let Some(Reverse((cost, vertex))) = queue.pop() {
        if best[vertex] != Some(cost) {
            continue;
        }
        for &(next, edge) in &neighbors[vertex] {
            let candidate = cost.max(edge);
            if best[next].is_none_or(|previous| candidate < previous) {
                best[next] = Some(candidate);
                queue.push(Reverse((candidate, next)));
            }
        }
    }
    Some(best)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chooses_smaller_worst_edge_over_short_direct_path() {
        assert_eq!(
            minimum_bottleneck_distances(4, &[(0, 2, 9), (0, 1, 5), (1, 2, 5)], 0),
            Some(vec![Some(0), Some(5), Some(5), None])
        );
    }

    #[test]
    fn rejects_bad_vertex() {
        assert_eq!(minimum_bottleneck_distances(1, &[(0, 1, 2)], 0), None);
    }
}
