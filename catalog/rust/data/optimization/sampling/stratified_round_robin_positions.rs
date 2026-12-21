//! Select up to the requested total count by round-robin position across disjoint strata.

/// Select up to the requested total count by round-robin position across disjoint strata.
///
/// Group lengths are caller supplied; returns the available positions if total data is smaller than count.
#[must_use]
pub fn stratified_round_robin_positions(
    groups: &[usize],
    count: usize,
) -> Option<Vec<(usize, usize)>> {
    let mut active: std::collections::VecDeque<_> = groups
        .iter()
        .enumerate()
        .filter(|(_, size)| **size != 0)
        .map(|(group, _)| (group, 0_usize))
        .collect();
    let output_count = groups
        .iter()
        .fold(0_usize, |sum, &size| sum.saturating_add(size))
        .min(count);
    let mut selected = Vec::new();
    selected.try_reserve_exact(output_count).ok()?;
    while selected.len() < count {
        let Some((group, position)) = active.pop_front() else {
            break;
        };
        selected.push((group, position));
        let next = position.checked_add(1)?;
        if next < groups[group] {
            active.push_back((group, next));
        }
    }
    Some(selected)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_unrepresentable_output_count() {
        assert_eq!(
            stratified_round_robin_positions(&[usize::MAX], usize::MAX),
            None
        );
    }

    #[test]
    fn spreads_preview_across_remaining_groups() {
        assert_eq!(
            stratified_round_robin_positions(&[3, 0, 2, 1], 5),
            Some(vec![(0, 0), (2, 0), (3, 0), (0, 1), (2, 1)])
        );
    }

    #[test]
    fn returns_available_positions_when_count_exceeds_population() {
        assert_eq!(
            stratified_round_robin_positions(&[1, 2], 5),
            Some(vec![(0, 0), (1, 0), (1, 1)])
        );
    }
}
