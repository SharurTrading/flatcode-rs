//! Calculate elapsed ticks after excluding ordered nonoverlapping paused intervals.

/// Calculate elapsed ticks after excluding ordered nonoverlapping paused intervals.
///
/// All pause intervals are half-open and must lie wholly within start through end.
#[must_use]
pub fn elapsed_without_pauses(start: u64, end: u64, pauses: &[(u64, u64)]) -> Option<u64> {
    let mut elapsed = end.checked_sub(start)?;
    let mut prior = start;
    for &(from, until) in pauses {
        if from < prior || until > end {
            return None;
        }
        elapsed = elapsed.checked_sub(until.checked_sub(from)?)?;
        prior = until;
    }
    Some(elapsed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn subtracts_disjoint_pauses() {
        assert_eq!(
            elapsed_without_pauses(10, 30, &[(11, 15), (20, 25)]),
            Some(11)
        );
    }

    #[test]
    fn rejects_overlapping_pauses() {
        assert_eq!(elapsed_without_pauses(0, 10, &[(1, 5), (4, 8)]), None);
    }
}
