//! Encode an unsigned integer as canonical uppercase base-36 digits.

/// Encode an unsigned integer as canonical uppercase base-36 digits.
///
/// Zero encodes as one zero; nonzero values have no redundant leading zeroes.
// The remainder is below 36, so it is a valid index into the ASCII digit table.
#[allow(clippy::arithmetic_side_effects, clippy::cast_possible_truncation)]
#[must_use]
pub fn base36_unsigned_encode(mut value: u64) -> String {
    const DIGITS: &[u8; 36] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ";
    let mut digits = Vec::new();
    loop {
        let index = (value % 36) as usize;
        digits.push(char::from(DIGITS[index]));
        value /= 36;
        if value == 0 {
            break;
        }
    }
    digits.into_iter().rev().collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_multiple_base36_digits() {
        assert_eq!(base36_unsigned_encode(1295), "ZZ");
    }

    #[test]
    fn uses_single_digit_for_zero() {
        assert_eq!(base36_unsigned_encode(0), "0");
    }
}
