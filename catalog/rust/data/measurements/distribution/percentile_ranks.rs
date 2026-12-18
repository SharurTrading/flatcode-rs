//! Nearest-rank percentiles.

/// Returns quantile samples in request order, or none if any percentile is outside 1..=100.
#[must_use]
pub fn percentile_ranks<T: Ord + Copy>(samples: &[T], percents: &[u8]) -> Option<Vec<T>> {
    if percents.iter().any(|p| !(1..=100).contains(p)) {
        return None;
    }
    if samples.is_empty() || percents.is_empty() {
        return Some(Vec::new());
    }
    let mut sorted = samples.to_vec();
    sorted.sort_unstable();
    percents
        .iter()
        .map(|&p| {
            let n = u128::try_from(sorted.len()).ok()?;
            let rank = n.checked_mul(u128::from(p))?.div_ceil(100);
            sorted
                .get(usize::try_from(rank.checked_sub(1)?).ok()?)
                .copied()
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn returns_nearest_rank_percentiles_in_request_order() {
        assert_eq!(
            percentile_ranks(&[4, 2, 1, 3], &[100, 50, 1, 50]),
            Some(vec![4, 2, 1, 2])
        );
    }

    #[test]
    fn rejects_percentile_requests_outside_one_to_one_hundred() {
        assert_eq!(percentile_ranks::<u64>(&[], &[0]), None);
        assert_eq!(percentile_ranks(&[u64::MAX], &[101]), None);
    }

    #[test]
    fn empty_samples_return_empty_percentiles() {
        assert_eq!(percentile_ranks::<i32>(&[], &[100]), Some(vec![]));
    }
}
