//! Encode an unsigned integer in canonical little-endian base-128 variable-length form.

/// Encode an unsigned integer in canonical little-endian base-128 variable-length form.
///
/// Each nonfinal byte uses its high bit as continuation; every u64 fits at most ten bytes.
#[must_use]
pub fn encode_unsigned_leb128(mut value: u64) -> Vec<u8> {
    let mut output = Vec::with_capacity(10);
    loop {
        let mut byte = value.to_le_bytes()[0] & 0x7f;
        value >>= 7;
        if value != 0 {
            byte |= 0x80;
        }
        output.push(byte);
        if value == 0 {
            break;
        }
    }
    output
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_multi_byte_and_zero_values() {
        assert_eq!(
            [encode_unsigned_leb128(624_485), encode_unsigned_leb128(0)],
            [vec![0xe5, 0x8e, 0x26], vec![0]]
        );
    }

    #[test]
    fn encodes_largest_unsigned_value() {
        assert_eq!(
            encode_unsigned_leb128(u64::MAX),
            vec![255, 255, 255, 255, 255, 255, 255, 255, 255, 1]
        );
    }
}
