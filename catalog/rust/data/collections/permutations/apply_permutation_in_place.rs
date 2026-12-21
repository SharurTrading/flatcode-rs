//! Reorder uniquely owned values in place from a validated zero-based permutation.

/// Reorder uniquely owned values in place from a validated zero-based permutation.
///
/// Order maps each output position to an original position; invalid orders return false without changing values.
#[must_use]
pub fn apply_permutation_in_place<T>(values: &mut [T], order: &[usize]) -> bool {
    if values.len() != order.len()
        || crate::inverse_permutation::inverse_permutation(order).is_none()
    {
        return false;
    }
    let mut visited = vec![false; values.len()];
    for start in 0..values.len() {
        if visited[start] {
            continue;
        }
        let mut current = start;
        while order[current] != start {
            let next = order[current];
            values.swap(current, next);
            visited[current] = true;
            current = next;
        }
        visited[current] = true;
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reorders_noncopy_values() {
        assert_eq!(
            {
                let mut values = [String::from("a"), String::from("b"), String::from("c")];
                (apply_permutation_in_place(&mut values, &[2, 0, 1]), values)
            },
            (
                true,
                [String::from("c"), String::from("a"), String::from("b")]
            )
        );
    }

    #[test]
    fn rejects_invalid_reorder_before_mutation() {
        assert_eq!(
            {
                let mut values = [1, 2, 3];
                (apply_permutation_in_place(&mut values, &[1, 1, 2]), values)
            },
            (false, [1, 2, 3])
        );
    }
}
