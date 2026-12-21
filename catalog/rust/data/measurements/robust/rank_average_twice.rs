//! Assign each observation twice its one-based average rank, with tied values sharing a rank.

/// Assign each observation twice its one-based average rank, with tied values sharing a rank.
///
/// Ranks ascend by value; output preserves observation positions.
// Rank indexes remain within the sorted index buffer and their widened sum fits u128.
#[allow(clippy::arithmetic_side_effects)]
#[must_use]
pub fn rank_average_twice<T: Ord>(values: &[T]) -> Vec<u128> {
    let mut indexes: Vec<_> = (0..values.len()).collect();
    indexes.sort_unstable_by_key(|&index| &values[index]);
    let mut ranks = vec![0; values.len()];
    let mut start = 0;
    while start < indexes.len() {
        let end = start
            + indexes[start..].partition_point(|&index| values[index] == values[indexes[start]]);
        let twice_rank = start as u128 + 1 + end as u128;
        for &index in &indexes[start..end] {
            ranks[index] = twice_rank;
        }
        start = end;
    }
    ranks
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn assigns_equal_midrank_to_ties() {
        assert_eq!(rank_average_twice(&[9, 3, 3, 7]), vec![8, 3, 3, 6]);
    }

    #[test]
    fn preserves_input_positions() {
        assert_eq!(rank_average_twice(&[4, 1, 3]), vec![6, 2, 4]);
    }
}
