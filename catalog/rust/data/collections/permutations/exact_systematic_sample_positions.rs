//! Choose a deterministic evenly spread sample of distinct positions over an index population.

/// Choose a deterministic evenly spread sample of distinct positions over an index population.
///
/// Sample size must not exceed population; positions use the center of equal-width rational strata rounded down.
// The product of two usize-sized indexes fits u128 on supported hosts; the sample count is positive.
#[allow(clippy::arithmetic_side_effects)]
#[must_use]
pub fn exact_systematic_sample_positions(population: usize, count: usize) -> Option<Vec<usize>> {
    if count > population {
        return None;
    }
    if count == 0 {
        return Some(Vec::new());
    }
    let mut result = Vec::new();
    result.try_reserve_exact(count).ok()?;
    for stratum in 0..count {
        let center = (stratum as u128 * population as u128).checked_add(population as u128 / 2)?;
        let position = center / count as u128;
        result.push(usize::try_from(position).ok()?);
    }
    Some(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chooses_stratum_midpoints() {
        assert_eq!(
            exact_systematic_sample_positions(10, 3),
            Some(vec![1, 5, 8])
        );
    }

    #[test]
    fn handles_full_sample_and_invalid_size() {
        assert_eq!(
            [
                exact_systematic_sample_positions(3, 3),
                exact_systematic_sample_positions(2, 3)
            ],
            [Some(vec![0, 1, 2]), None]
        );
    }
}
