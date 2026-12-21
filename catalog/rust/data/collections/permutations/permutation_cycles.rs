//! Decompose a validated zero-based permutation into disjoint cycles.

/// Decompose a validated zero-based permutation into disjoint cycles.
///
/// Cycles begin at their smallest index and appear in ascending order of their first index.
#[must_use]
pub fn permutation_cycles(order: &[usize]) -> Option<Vec<Vec<usize>>> {
    crate::inverse_permutation::inverse_permutation(order)?;
    let mut visited = vec![false; order.len()];
    let mut cycles = Vec::new();
    for start in 0..order.len() {
        if visited[start] {
            continue;
        }
        let mut cycle = Vec::new();
        let mut position = start;
        while !visited[position] {
            visited[position] = true;
            cycle.push(position);
            position = order[position];
        }
        cycles.push(cycle);
    }
    Some(cycles)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reports_cycles_in_deterministic_order() {
        assert_eq!(
            permutation_cycles(&[2, 1, 0, 4, 3]),
            Some(vec![vec![0, 2], vec![1], vec![3, 4]])
        );
    }

    #[test]
    fn rejects_invalid_permutation() {
        assert_eq!(permutation_cycles(&[1, 1]), None);
    }
}
