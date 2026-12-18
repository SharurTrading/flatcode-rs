//! As-of observation join.

/// Returns one optional borrowed value per tick, or none for unsorted input.
#[must_use]
pub fn as_of_values<'a, T>(
    readings: &'a [(u64, T)],
    ticks: &[u64],
    max_age_ticks: u64,
) -> Option<Vec<Option<&'a T>>> {
    if !ticks.is_sorted() || !readings.is_sorted_by(|a, b| a.0 <= b.0) {
        return None;
    }
    let mut source = readings.iter().peekable();
    let mut latest = None;
    let mut out = Vec::with_capacity(ticks.len());
    for &tick in ticks {
        while let Some(item) = source.next_if(|(time, _)| *time <= tick) {
            latest = Some(item);
        }
        out.push(
            latest
                .filter(|(time, _)| tick.saturating_sub(*time) <= max_age_ticks)
                .map(|(_, value)| value),
        );
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn uses_latest_value_including_ties_and_respects_age_limit() {
        assert_eq!(
            as_of_values(&[(5, 1), (5, 2), (9, 3)], &[3, 5, 7, 8, 9], 2),
            Some(vec![None, Some(&2), Some(&2), None, Some(&3)])
        );
    }

    #[test]
    fn rejects_unsorted_samples_or_queries_even_if_the_other_is_empty() {
        assert_eq!(as_of_values(&[(5, 1), (1, 2)], &[], 0), None);
        assert_eq!(as_of_values::<u8>(&[], &[9, 8], 0), None);
    }
}
