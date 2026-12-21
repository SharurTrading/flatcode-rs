//! Advance a sequence to the next distinct lexicographic permutation in place.

/// Advance a sequence to the next distinct lexicographic permutation in place.
///
/// Returns false without mutation for the lexicographically final ordering.
// Pivot is found in a two-element window, so the next index is within the slice.
#[allow(clippy::arithmetic_side_effects)]
#[must_use]
pub fn next_lexicographic_permutation<T: Ord>(values: &mut [T]) -> bool {
    let Some(pivot) = values.windows(2).rposition(|pair| pair[0] < pair[1]) else {
        return false;
    };
    let Some(next) = values.iter().rposition(|value| *value > values[pivot]) else {
        return false;
    };
    values.swap(pivot, next);
    values[pivot + 1..].reverse();
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn advances_with_duplicate_values() {
        assert_eq!(
            {
                let mut values = [1, 3, 3, 2];
                (next_lexicographic_permutation(&mut values), values)
            },
            (true, [2, 1, 3, 3])
        );
    }

    #[test]
    fn leaves_final_permutation_unchanged() {
        assert_eq!(
            {
                let mut values = [3, 2, 1];
                (next_lexicographic_permutation(&mut values), values)
            },
            (false, [3, 2, 1])
        );
    }
}
