//! Compute maximum directed flow and the source side of a minimum cut.

/// Invalid flow network or an exceeded resource bound.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FlowError {
    /// An edge endpoint or terminal is invalid, or terminals coincide.
    Vertex,
    /// Residual matrix exceeds its cell budget.
    Budget,
    /// Residual matrix storage could not be reserved.
    Capacity,
    /// Capacity or total flow exceeds the represented type.
    Overflow,
}

/// Maximum flow and a corresponding minimum cut.
#[derive(Debug, PartialEq, Eq)]
pub struct FlowResult {
    /// Exact maximum flow value.
    pub value: u128,
    /// Vertices reachable from the source in the final residual graph.
    pub source_side: Vec<usize>,
}

/// Compute flow and a minimum cut with breadth-first augmenting paths.
///
/// # Errors
/// Returns typed errors for invalid vertices, arithmetic overflow, excessive cell budget or residual storage allocation failure.
pub fn maximum_directed_flow(
    vertices: usize,
    edges: &[(usize, usize, u64)],
    source: usize,
    sink: usize,
    max_cells: usize,
) -> Result<FlowResult, FlowError> {
    if source >= vertices || sink >= vertices || source == sink {
        return Err(FlowError::Vertex);
    }
    let cells = vertices.checked_mul(vertices).ok_or(FlowError::Budget)?;
    if cells > max_cells {
        return Err(FlowError::Budget);
    }
    let mut residual = Vec::new();
    residual
        .try_reserve_exact(cells)
        .map_err(|_| FlowError::Capacity)?;
    residual.resize(cells, 0_u128);
    for &(from, to, capacity) in edges {
        if from >= vertices || to >= vertices {
            return Err(FlowError::Vertex);
        }
        let cell = &mut residual[coordinate(from, to, vertices)];
        *cell = cell
            .checked_add(u128::from(capacity))
            .ok_or(FlowError::Overflow)?;
    }
    let mut value = 0_u128;
    loop {
        let mut previous = vec![None; vertices];
        previous[source] = Some(source);
        let mut queue = std::collections::VecDeque::from([source]);
        while let Some(vertex) = queue.pop_front() {
            for (next, &capacity) in residual[coordinate(vertex, 0, vertices)..][..vertices]
                .iter()
                .enumerate()
            {
                if capacity != 0 && previous[next].is_none() {
                    previous[next] = Some(vertex);
                    queue.push_back(next);
                }
            }
        }
        if previous[sink].is_none() {
            let source_side = previous
                .iter()
                .enumerate()
                .filter_map(|(index, parent)| parent.is_some().then_some(index))
                .collect();
            return Ok(FlowResult { value, source_side });
        }
        let mut bottleneck = u128::MAX;
        let mut cursor = sink;
        while cursor != source {
            let predecessor = previous[cursor].ok_or(FlowError::Vertex)?;
            bottleneck = bottleneck.min(residual[coordinate(predecessor, cursor, vertices)]);
            cursor = predecessor;
        }
        cursor = sink;
        while cursor != source {
            let predecessor = previous[cursor].ok_or(FlowError::Vertex)?;
            residual[coordinate(predecessor, cursor, vertices)] = residual
                [coordinate(predecessor, cursor, vertices)]
            .checked_sub(bottleneck)
            .ok_or(FlowError::Overflow)?;
            residual[coordinate(cursor, predecessor, vertices)] = residual
                [coordinate(cursor, predecessor, vertices)]
            .checked_add(bottleneck)
            .ok_or(FlowError::Overflow)?;
            cursor = predecessor;
        }
        value = value.checked_add(bottleneck).ok_or(FlowError::Overflow)?;
    }
}

// Both coordinates are validated and the square cell count has been checked.
#[allow(clippy::arithmetic_side_effects)]
fn coordinate(row: usize, column: usize, width: usize) -> usize {
    row * width + column
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_unrepresentable_matrix_storage() {
        let vertices = 1_usize << (usize::BITS.saturating_sub(2) / 2);
        assert_eq!(
            maximum_directed_flow(vertices, &[], 0, 1, usize::MAX),
            Err(FlowError::Capacity)
        );
    }

    #[test]
    fn finds_maximum_flow_and_cut() {
        assert_eq!(
            maximum_directed_flow(
                4,
                &[(0, 1, 3), (0, 2, 2), (1, 2, 1), (1, 3, 2), (2, 3, 3)],
                0,
                3,
                16
            ),
            Ok(FlowResult {
                value: 5,
                source_side: vec![0]
            })
        );
    }

    #[test]
    fn supports_parallel_edges() {
        assert_eq!(
            maximum_directed_flow(2, &[(0, 1, 2), (0, 1, 4)], 0, 1, 4),
            Ok(FlowResult {
                value: 6,
                source_side: vec![0]
            })
        );
    }

    #[test]
    fn rejects_excessive_matrix_budget() {
        assert_eq!(
            maximum_directed_flow(4, &[], 0, 3, 15),
            Err(FlowError::Budget)
        );
    }

    #[test]
    fn matches_minimum_cut_enumeration_on_small_networks() {
        let edges = [(0, 1, 2), (0, 2, 1), (1, 2, 1), (1, 3, 1), (2, 3, 2)];
        for edge_mask in 0..32_u8 {
            let enabled: Vec<_> = edges
                .iter()
                .enumerate()
                .filter(|(index, _)| edge_mask & (1 << index) != 0)
                .map(|(_, edge)| *edge)
                .collect();
            let result = maximum_directed_flow(4, &enabled, 0, 3, 16).expect("valid");
            let expected = [1_u8, 3, 5, 7]
                .into_iter()
                .map(|cut| {
                    enabled
                        .iter()
                        .filter(|&&(from, to, _)| cut & (1 << from) != 0 && cut & (1 << to) == 0)
                        .map(|&(_, _, cap)| u128::from(cap))
                        .sum::<u128>()
                })
                .min()
                .expect("four cuts");
            assert_eq!(result.value, expected);
        }
    }
}
