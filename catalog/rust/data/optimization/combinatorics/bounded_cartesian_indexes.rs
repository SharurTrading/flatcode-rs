//! Enumerate Cartesian-product positions in lexicographic order subject to an output count budget.

/// Enumerate Cartesian-product positions in lexicographic order subject to an output count budget.
///
/// An empty set of dimensions yields one empty tuple; any zero-sized dimension yields no tuples.
#[must_use]
pub fn bounded_cartesian_indexes(lengths: &[usize], max_outputs: usize) -> Option<Vec<Vec<usize>>> {
    if lengths.contains(&0) {
        return Some(Vec::new());
    }
    let count = lengths
        .iter()
        .try_fold(1_usize, |count, &length| count.checked_mul(length))?;
    if count > max_outputs {
        return None;
    }
    // Bound the representation of the complete nested output as well as the tuple count.
    let index_count = count.checked_mul(lengths.len())?;
    std::alloc::Layout::array::<usize>(index_count).ok()?;
    let mut result = Vec::new();
    result.try_reserve_exact(count).ok()?;
    for rank in 0..count {
        let mut rank = rank;
        let mut indexes = Vec::new();
        indexes.try_reserve_exact(lengths.len()).ok()?;
        indexes.resize(lengths.len(), 0);
        for (index, &length) in indexes.iter_mut().rev().zip(lengths.iter().rev()) {
            *index = rank.checked_rem(length)?;
            rank = rank.checked_div(length)?;
        }
        result.push(indexes);
    }
    Some(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_unrepresentable_tuple_storage() {
        assert_eq!(
            bounded_cartesian_indexes(&[usize::MAX, 1], usize::MAX),
            None
        );
    }

    #[test]
    fn enumerates_product_in_lexicographic_order() {
        assert_eq!(
            bounded_cartesian_indexes(&[2, 3], 6),
            Some(vec![
                vec![0, 0],
                vec![0, 1],
                vec![0, 2],
                vec![1, 0],
                vec![1, 1],
                vec![1, 2]
            ])
        );
    }

    #[test]
    fn enforces_budget_and_empty_conventions() {
        assert_eq!(
            [
                bounded_cartesian_indexes(&[2, 3], 5),
                bounded_cartesian_indexes(&[0, 4], 0),
                bounded_cartesian_indexes(&[], 1)
            ],
            [None, Some(vec![]), Some(vec![vec![]])]
        );
    }
}
