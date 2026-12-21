//! Decode packed binary-coded decimal with one decimal digit in each nibble.

/// Decode packed binary-coded decimal with one decimal digit in each nibble.
///
/// Both nibbles must be below ten; leading zeros are accepted; overflow returns None.
#[must_use]
pub fn decode_packed_bcd(bytes: &[u8]) -> Option<u64> {
    let mut result = 0_u64;
    for &byte in bytes {
        for digit in [byte >> 4, byte & 15] {
            if digit >= 10 {
                return None;
            }
            result = result.checked_mul(10)?.checked_add(u64::from(digit))?;
        }
    }
    Some(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_decimal_nibbles() {
        assert_eq!(decode_packed_bcd(&[0x01, 0x23, 0x45]), Some(12345));
    }

    #[test]
    fn rejects_invalid_decimal_digit() {
        assert_eq!(decode_packed_bcd(&[0x2a]), None);
    }

    #[test]
    fn rejects_wide_decimal_value() {
        assert_eq!(decode_packed_bcd(&[0x99; 11]), None);
    }
}
