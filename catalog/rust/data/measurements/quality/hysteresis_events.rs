//! Two-threshold state transitions.

/// Returns indexed state changes, or none when the thresholds overlap.
#[must_use]
pub fn hysteresis_events<T: Ord>(
    values: &[T],
    low: &T,
    high: &T,
    mut active: bool,
) -> Option<Vec<(usize, bool)>> {
    if low >= high {
        return None;
    }
    let mut events = Vec::new();
    for (i, value) in values.iter().enumerate() {
        if (active && value <= low) || (!active && value >= high) {
            active = !active;
            events.push((i, active));
        }
    }
    Some(events)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn records_transitions_only_at_threshold_crossings() {
        assert_eq!(
            hysteresis_events(&[5, 10, 8, 11, 4, 5, 10], &4, &10, false),
            Some(vec![(1, true), (4, false), (6, true)])
        );
        assert_eq!(
            hysteresis_events(&[0, 3], &0, &1, true),
            Some(vec![(0, false), (1, true)])
        );
    }

    #[test]
    fn rejects_equal_thresholds() {
        assert_eq!(hysteresis_events(&[], &2, &2, false), None);
    }
}
