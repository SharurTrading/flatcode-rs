//! Age of last observed timestamps.

/// Returns age in source ticks or absence before the first observation.
///
/// # Errors
/// Reports the position of a non-increasing source timestamp.
pub fn sample_age(observed: &[u64], queries: &[u64]) -> Result<Vec<Option<u64>>, usize> {
    if let Some(index) = observed.windows(2).position(|pair| pair[0] >= pair[1]) {
        return Err(index.saturating_add(1));
    }
    Ok(queries
        .iter()
        .map(|&query| {
            let index = observed.partition_point(|&tick| tick <= query);
            index
                .checked_sub(1)
                .and_then(|position| observed.get(position))
                .and_then(|&tick| query.checked_sub(tick))
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_age_and_absence_in_arbitrary_query_order() {
        assert_eq!(
            sample_age(&[2, 7], &[9, 0, 6, 7]),
            Ok(vec![Some(2), None, Some(4), Some(0)])
        );
    }

    #[test]
    fn handles_maximum_time() {
        assert_eq!(sample_age(&[0], &[u64::MAX]), Ok(vec![Some(u64::MAX)]));
    }

    #[test]
    fn rejects_repeated_observation_time() {
        assert_eq!(sample_age(&[2, 2], &[3]), Err(1));
    }
}
