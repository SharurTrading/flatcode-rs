//! Stale intervals following observed heartbeat deadlines.

use std::ops::Range;
/// Invalid heartbeat timeline.
#[derive(Debug, PartialEq, Eq)]
pub enum FreshnessError {
    /// Heartbeat time repeats or decreases.
    Order,
    /// A heartbeat occurs after report end.
    BeyondEnd,
}
/// Reports half-open stale intervals after the inclusive freshness deadline.
///
/// # Errors
/// Rejects invalid heartbeat ordering and observations after report end.
pub fn freshness_transitions(
    heartbeats: &[u64],
    end: u64,
    max_age: u64,
) -> Result<Vec<Range<u64>>, FreshnessError> {
    if heartbeats.windows(2).any(|pair| pair[0] >= pair[1]) {
        return Err(FreshnessError::Order);
    }
    if heartbeats.last().is_some_and(|&tick| tick > end) {
        return Err(FreshnessError::BeyondEnd);
    }
    let mut stale = Vec::new();
    for (position, &tick) in heartbeats.iter().enumerate() {
        let until = heartbeats
            .get(position.saturating_add(1))
            .copied()
            .unwrap_or(end);
        if let Some(from) = tick
            .checked_add(max_age)
            .and_then(|deadline| deadline.checked_add(1))
            .filter(|&from| from < until)
        {
            stale.push(from..until);
        }
    }
    Ok(stale)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn includes_terminal_gap_and_excludes_exact_deadline() {
        assert_eq!(
            freshness_transitions(&[1, 4, 7], 12, 2),
            Ok(std::iter::once(10..12).collect())
        );
    }

    #[test]
    fn maximum_deadline_never_wraps() {
        assert_eq!(
            freshness_transitions(&[u64::MAX], u64::MAX, u64::MAX),
            Ok(vec![])
        );
    }

    #[test]
    fn rejects_unordered_and_future_observations() {
        assert_eq!(
            freshness_transitions(&[2, 1], 9, 1),
            Err(FreshnessError::Order)
        );
        assert_eq!(
            freshness_transitions(&[10], 9, 1),
            Err(FreshnessError::BeyondEnd)
        );
    }
}
