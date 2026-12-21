//! Convert a binary counter value to reflected Gray code.

/// Convert a binary counter value to reflected Gray code.
///
/// Every input fits its corresponding Gray code; neighboring nonwrapping counter values differ in one bit.
#[must_use]
pub fn gray_counter_encode(value: u64) -> u64 {
    value ^ (value >> 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_known_gray_sequence() {
        assert_eq!(
            [0, 1, 2, 3, 4, 5, 6, 7].map(gray_counter_encode),
            [0, 1, 3, 2, 6, 7, 5, 4]
        );
    }

    #[test]
    fn preserves_single_bit_transition_for_small_counter_range() {
        assert!((0..255).all(|value| {
            (gray_counter_encode(value) ^ gray_counter_encode(value + 1)).is_power_of_two()
        }));
    }
}
