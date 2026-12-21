//! Expand a least-significant-bit-first bitmap while validating its exact size and padding.

/// Expand a least-significant-bit-first bitmap while validating its exact size and padding.
///
/// Byte length is the ceiling of bits over eight; unused high bits in the last byte must be zero.
// Remainder and bit positions never exceed seven; final-byte padding is checked.
#[allow(clippy::arithmetic_side_effects)]
#[must_use]
pub fn decode_boolean_bitmap(bytes: &[u8], bits: usize) -> Option<Vec<bool>> {
    if bytes.len() != bits.div_ceil(8) {
        return None;
    }
    let remaining = bits % 8;
    if remaining != 0 && bytes.last().is_some_and(|last| last >> remaining != 0) {
        return None;
    }
    let mut output = Vec::new();
    output.try_reserve_exact(bits).ok()?;
    for &byte in bytes {
        for position in 0..8 {
            if output.len() == bits {
                break;
            }
            output.push(byte & (1 << position) != 0);
        }
    }
    Some(output)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_low_bits_first() {
        assert_eq!(
            decode_boolean_bitmap(&[0b00101], 5),
            Some(vec![true, false, true, false, false])
        );
    }

    #[test]
    fn checks_padding_and_exact_length() {
        assert_eq!(
            [
                decode_boolean_bitmap(&[0b1000_0000], 7),
                decode_boolean_bitmap(&[0, 0], 1)
            ],
            [None, None]
        );
    }
}
