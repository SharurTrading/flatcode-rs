//! Recover the original value of a reflected binary Gray counter.

/// Recover the original value of a reflected binary Gray counter.
///
/// Every u64 Gray word maps bijectively to a binary counter value.
// Shift distances double only while below 64, so every shift is valid and the loop terminates.
#[allow(clippy::arithmetic_side_effects)]
#[must_use]
pub fn gray_counter_decode(gray: u64) -> u64 {
    let mut value = gray;
    let mut shift = 1;
    while shift < 64 {
        value ^= value >> shift;
        shift *= 2;
    }
    value
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_known_reflected_codes() {
        assert_eq!(
            [0, 1, 3, 2, 6, 7, 5, 4].map(gray_counter_decode),
            [0, 1, 2, 3, 4, 5, 6, 7]
        );
    }

    #[test]
    fn decodes_maximum_counter_gray_word() {
        assert_eq!(gray_counter_decode(1_u64 << 63), u64::MAX);
    }
}
