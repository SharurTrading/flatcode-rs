//! Calculate missing inclusive sequence spans without expanding the window.
use std::ops::RangeInclusive;

/// Lists gaps in ascending order. Observations outside the window are ignored.
/// Returns `None` for a reversed expected window.
#[must_use]
pub fn missing_sequence_ranges(
    first: u64,
    last: u64,
    received: &[u64],
) -> Option<Vec<RangeInclusive<u64>>> {
    if first > last {
        return None;
    }
    let mut ordered: Vec<_> = received
        .iter()
        .copied()
        .filter(|n| (first..=last).contains(n))
        .collect();
    ordered.sort_unstable();
    ordered.dedup();
    let mut cursor = first;
    let mut gaps = Vec::new();
    for number in ordered {
        if cursor < number {
            gaps.push(cursor..=number.checked_sub(1)?);
        }
        if number == last {
            return Some(gaps);
        }
        cursor = number.checked_add(1)?;
    }
    gaps.push(cursor..=last);
    Some(gaps)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn finds_interior_and_endpoint_gaps_despite_duplicate_observations() {
        assert_eq!(
            missing_sequence_ranges(1, 7, &[6, 2, 2, 4, 8, 0]),
            Some(vec![1..=1, 3..=3, 5..=5, 7..=7])
        );
    }
    #[test]
    fn handles_max_sequence_and_complete_window() {
        assert_eq!(
            missing_sequence_ranges(u64::MAX, u64::MAX, &[u64::MAX]),
            Some(vec![])
        );
        assert_eq!(
            missing_sequence_ranges(0, u64::MAX, &[]),
            Some(std::iter::once(0..=u64::MAX).collect())
        );
    }
    #[test]
    fn rejects_reversed_window() {
        assert_eq!(missing_sequence_ranges(2, 1, &[]), None);
    }
}
