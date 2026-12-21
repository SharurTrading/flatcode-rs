//! Find the zero-based colexicographic rank of a fixed-size subset.

/// Find the zero-based colexicographic rank of a fixed-size subset.
///
/// Indexes must be strictly increasing and within a population of at most 64.
#[must_use]
pub fn combination_rank(indexes: &[u32], population: u32) -> Option<u64> {
    if population > 64
        || indexes.windows(2).any(|pair| pair[0] >= pair[1])
        || indexes.last().is_some_and(|&index| index >= population)
    {
        return None;
    }
    let mut rank = 0_u64;
    for (position, &index) in indexes.iter().enumerate() {
        let choose = u32::try_from(position).ok()?.checked_add(1)?;
        rank = rank.checked_add(crate::binomial_coefficient::binomial_coefficient(
            index, choose,
        )?)?;
    }
    Some(rank)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn computes_colexicographic_rank() {
        assert_eq!(combination_rank(&[1, 3, 4], 6), Some(8));
    }

    #[test]
    fn rejects_nonincreasing_subset() {
        assert_eq!(
            [combination_rank(&[1, 1], 6), combination_rank(&[6], 6)],
            [None, None]
        );
    }
}
