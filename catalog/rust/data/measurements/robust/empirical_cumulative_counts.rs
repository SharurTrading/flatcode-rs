//! Return distinct sorted observations paired with their cumulative occurrence count.

/// Return distinct sorted observations paired with their cumulative occurrence count.
///
/// Equal observations share one output point; counts use full sample multiplicity.
// Individual and cumulative counts are bounded by the observation count.
#[allow(clippy::arithmetic_side_effects)]
#[must_use]
pub fn empirical_cumulative_counts<T: Ord>(values: &[T]) -> Vec<(&T, usize)> {
    let mut counts = std::collections::BTreeMap::<&T, usize>::new();
    for value in values {
        *counts.entry(value).or_default() += 1;
    }
    let mut total = 0;
    counts
        .into_iter()
        .map(|(value, count)| {
            total += count;
            (value, total)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accumulates_in_sorted_value_order() {
        assert_eq!(
            empirical_cumulative_counts(&[3, 1, 3, 2]),
            vec![(&1, 1), (&2, 2), (&3, 4)]
        );
    }

    #[test]
    fn handles_empty_distribution() {
        assert_eq!(empirical_cumulative_counts::<u8>(&[]), vec![]);
    }
}
