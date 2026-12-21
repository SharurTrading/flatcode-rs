//! Compute the minimum count of insertions, deletions and substitutions between sequences.

/// Compute the minimum count of insertions, deletions and substitutions between sequences.
///
/// Every edit costs one; caller bounds the full dynamic-programming cell count.
// The cell budget bounds dimensions, and costs never exceed the represented prefix lengths.
#[allow(clippy::arithmetic_side_effects)]
#[must_use]
pub fn levenshtein_distance<T: Eq>(left: &[T], right: &[T], max_cells: usize) -> Option<usize> {
    let (rows, columns) = (left.len().checked_add(1)?, right.len().checked_add(1)?);
    if rows.checked_mul(columns)? > max_cells {
        return None;
    }
    if left.is_empty() {
        return Some(right.len());
    }
    if right.is_empty() {
        return Some(left.len());
    }
    let mut previous = Vec::new();
    previous.try_reserve_exact(columns).ok()?;
    previous.extend(0..columns);
    let mut current = Vec::new();
    current.try_reserve_exact(columns).ok()?;
    current.resize(columns, 0);
    for (i, a) in left.iter().enumerate() {
        current[0] = i + 1;
        for (j, b) in right.iter().enumerate() {
            current[j + 1] = (previous[j + 1] + 1)
                .min(current[j] + 1)
                .min(previous[j] + usize::from(a != b));
        }
        std::mem::swap(&mut current, &mut previous);
    }
    previous.last().copied()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_substitution_as_one_edit() {
        assert_eq!(levenshtein_distance(b"kitten", b"sitting", 56), Some(3));
    }

    #[test]
    fn enforces_computation_budget() {
        assert_eq!(levenshtein_distance(b"abc", b"def", 15), None);
    }

    #[test]
    fn handles_empty_sequence() {
        assert_eq!(levenshtein_distance(b"", b"abc", 4), Some(3));
    }
}
