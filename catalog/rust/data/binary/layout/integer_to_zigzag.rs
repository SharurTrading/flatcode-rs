//! Map a signed integer to alternating nonnegative encodings around zero.

/// Map a signed integer to alternating nonnegative encodings around zero.
///
/// Uses the full i64 range and maps small magnitudes to small unsigned encodings.
#[must_use]
pub fn integer_to_zigzag(value: i64) -> u64 {
    (value.unsigned_abs() << 1).wrapping_sub(u64::from(value < 0))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn alternates_signs_by_magnitude() {
        assert_eq!([-2, -1, 0, 1, 2].map(integer_to_zigzag), [3, 1, 0, 2, 4]);
    }

    #[test]
    fn maps_extremes_without_loss() {
        assert_eq!(
            [integer_to_zigzag(i64::MIN), integer_to_zigzag(i64::MAX)],
            [u64::MAX, u64::MAX - 1]
        );
    }

    #[test]
    fn round_trips_small_signed_range() {
        for value in -1024..=1024_i64 {
            let encoded = integer_to_zigzag(value);
            let half = i64::try_from(encoded >> 1).expect("shifted value fits");
            assert_eq!(if encoded & 1 == 0 { half } else { !half }, value);
        }
    }
}
