//! Stale sampling intervals.

/// Returns pairs of consecutive timestamps too far apart or none for invalid ordering.
#[must_use]
pub fn sample_gaps(ticks: &[u64], max_gap_ticks: u64) -> Option<Vec<(u64, u64)>> {
    let mut gaps = Vec::new();
    for pair in ticks.windows(2) {
        let &[left, right] = pair else {
            return None;
        };
        let gap = right.checked_sub(left)?;
        if gap == 0 {
            return None;
        }
        if gap > max_gap_ticks {
            gaps.push((left, right));
        }
    }
    Some(gaps)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reports_gaps_strictly_longer_than_limit() {
        assert_eq!(sample_gaps(&[0, 4, 9, 13], 4), Some(vec![(4, 9)]));
        assert_eq!(sample_gaps(&[0, u64::MAX], 0), Some(vec![(0, u64::MAX)]));
    }

    #[test]
    fn rejects_duplicate_or_out_of_order_timestamps() {
        assert_eq!(sample_gaps(&[5, 5], 0), None);
        assert_eq!(sample_gaps(&[5, 6, 4], 1), None);
    }
}
