//! Compute the last sample index at or before a time offset.

/// Compute the last sample index at or before a time offset.
///
/// Samples start at offset zero; time is in nanoseconds; returns None if index exceeds u64.
// The product of u64 time and u32 frequency fits u128.
#[allow(clippy::arithmetic_side_effects)]
#[must_use]
pub fn sample_index_at_time_ns(nanoseconds: u64, rate_hz: std::num::NonZeroU32) -> Option<u64> {
    let product = u128::from(nanoseconds) * u128::from(rate_hz.get());
    u64::try_from(product / 1_000_000_000).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn floors_to_preceding_sample() {
        assert_eq!(
            sample_index_at_time_ns(750_000_000, std::num::NonZeroU32::new(3).expect("positive")),
            Some(2)
        );
    }

    #[test]
    fn rejects_excessive_sample_index() {
        assert_eq!(
            sample_index_at_time_ns(u64::MAX, std::num::NonZeroU32::MAX),
            None
        );
    }
}
