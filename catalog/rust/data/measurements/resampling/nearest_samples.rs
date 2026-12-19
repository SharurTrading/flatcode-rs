//! Nearest-neighbor alignment with an explicit distance limit.

/// Aligns each query to a nearby sample, preferring the earlier sample on ties.
///
/// # Errors
/// Returns the first non-increasing observation position.
pub fn nearest_samples<'a, T>(
    samples: &'a [(u64, T)],
    queries: &[u64],
    max_distance: u64,
) -> Result<Vec<Option<&'a T>>, usize> {
    if let Some(position) = samples.windows(2).position(|pair| pair[0].0 >= pair[1].0) {
        return Err(position.saturating_add(1));
    }
    Ok(queries
        .iter()
        .map(|&query| {
            let index = samples.partition_point(|(tick, _)| *tick < query);
            let previous = index
                .checked_sub(1)
                .and_then(|position| samples.get(position));
            let next = samples.get(index);
            previous
                .into_iter()
                .chain(next)
                .min_by_key(|(tick, _)| tick.abs_diff(query))
                .filter(|(tick, _)| tick.abs_diff(query) <= max_distance)
                .map(|(_, value)| value)
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chooses_earlier_on_equal_distance() {
        assert_eq!(
            nearest_samples(&[(2, "a"), (6, "b")], &[4, 5, 1], 2),
            Ok(vec![Some(&"a"), Some(&"b"), Some(&"a")])
        );
    }

    #[test]
    fn rejects_samples_beyond_distance() {
        assert_eq!(
            nearest_samples(&[(2, 1)], &[0, 2, 3], 0),
            Ok(vec![None, Some(&1), None])
        );
    }

    #[test]
    fn rejects_duplicate_source_time() {
        assert_eq!(nearest_samples(&[(1, 1), (1, 2)], &[], 4), Err(1));
    }
}
