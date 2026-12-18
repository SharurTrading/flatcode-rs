//! Map explicit entropy into a bounded delay interval.

/// Maps a caller-supplied 64-bit sample into the inclusive delay range.
///
/// This mapping is monotonic, uses widened integer arithmetic and preserves
/// both endpoints exactly. Returns `None` for reversed bounds. The caller
/// supplies entropy and schedules the resulting delay.
#[must_use]
pub fn jittered_delay(minimum: u64, maximum: u64, sample: u64) -> Option<u64> {
    let span = maximum.checked_sub(minimum)?;
    let offset = u128::from(span)
        .checked_mul(u128::from(sample))?
        .checked_div(u128::from(u64::MAX))?;
    minimum.checked_add(u64::try_from(offset).ok()?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_reversed_delay_bounds() {
        assert_eq!(jittered_delay(5, 4, 0), None);
    }

    #[test]
    fn maps_entropy_into_inclusive_delay_interval() {
        for (low, high) in [(0, 0), (10, 20), (0, u64::MAX), (u64::MAX, u64::MAX)] {
            assert_eq!(jittered_delay(low, high, 0), Some(low));
            assert_eq!(jittered_delay(low, high, u64::MAX), Some(high));
            let middle =
                jittered_delay(low, high, u64::MAX / 2).expect("ordered bounds permit a delay");
            assert!((low..=high).contains(&middle));
        }
        assert_eq!(jittered_delay(10, 20, u64::MAX / 2), Some(14));
    }
}
