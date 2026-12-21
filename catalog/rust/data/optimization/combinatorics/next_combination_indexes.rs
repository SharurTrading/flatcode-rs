//! Advance a strictly increasing combination of positions to the next lexicographic combination.

/// Advance a strictly increasing combination of positions to the next lexicographic combination.
///
/// Indexes must be distinct, sorted and within population; returns false without mutation at the final combination.
#[must_use]
pub fn next_combination_indexes(indexes: &mut [usize], population: usize) -> Option<bool> {
    if indexes.windows(2).any(|pair| pair[0] >= pair[1])
        || indexes.last().is_some_and(|&last| last >= population)
    {
        return None;
    }
    let spare = population.checked_sub(indexes.len())?;
    let pivot = (0..indexes.len())
        .rev()
        .find(|&index| indexes[index] < spare.saturating_add(index));
    let Some(pivot) = pivot else {
        return Some(false);
    };
    let mut next = indexes[pivot].checked_add(1)?;
    for index in indexes.get_mut(pivot..)? {
        *index = next;
        next = next.checked_add(1)?;
    }
    Some(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn advances_pivot_and_resets_suffix() {
        assert_eq!(
            {
                let mut values = [0, 3, 4];
                (next_combination_indexes(&mut values, 5), values)
            },
            (Some(true), [1, 2, 3])
        );
    }

    #[test]
    fn leaves_final_combination_unchanged() {
        assert_eq!(
            {
                let mut values = [2, 3, 4];
                (next_combination_indexes(&mut values, 5), values)
            },
            (Some(false), [2, 3, 4])
        );
    }

    #[test]
    fn rejects_duplicate_index() {
        assert_eq!(next_combination_indexes(&mut [1, 1], 3), None);
    }
}
