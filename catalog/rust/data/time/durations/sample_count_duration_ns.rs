//! Calculate the ceiling duration in nanoseconds for a sample count at a fixed rate.

/// Calculate the ceiling duration in nanoseconds for a sample count at a fixed rate.
///
/// Uses exact integer conversion and rejects results exceeding u64.
// The nanosecond product of a u64 sample count fits u128.
#[allow(clippy::arithmetic_side_effects)]
#[must_use]
pub fn sample_count_duration_ns(samples: u64, rate_hz: std::num::NonZeroU32) -> Option<u64> {
    let numerator = u128::from(samples) * 1_000_000_000;
    u64::try_from(numerator.div_ceil(u128::from(rate_hz.get()))).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rounds_fractional_nanosecond_up() {
        assert_eq!(
            sample_count_duration_ns(1, std::num::NonZeroU32::new(3).expect("positive")),
            Some(333_333_334)
        );
    }

    #[test]
    fn rejects_unrepresentable_duration() {
        assert_eq!(
            sample_count_duration_ns(u64::MAX, std::num::NonZeroU32::MIN),
            None
        );
    }
}
