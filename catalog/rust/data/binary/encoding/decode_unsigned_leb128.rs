//! Decode one canonical unsigned base-128 integer and return the consumed byte count.

/// Decode one canonical unsigned base-128 integer and return the consumed byte count.
///
/// Rejects unterminated, redundant and overflowing encodings; trailing unrelated bytes remain unconsumed.
#[must_use]
pub fn decode_unsigned_leb128(bytes: &[u8]) -> Option<(u64, usize)> {
    let mut value = 0_u64;
    for (index, &byte) in bytes.iter().take(10).enumerate() {
        let payload = u64::from(byte & 0x7f);
        if index == 9 && payload > 1 {
            return None;
        }
        if index > 0 && payload == 0 && byte & 0x80 == 0 {
            return None;
        }
        let shift = u32::try_from(index).ok()?.checked_mul(7)?;
        value |= payload.checked_shl(shift)?;
        if byte & 0x80 == 0 {
            return Some((value, index.checked_add(1)?));
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_known_value_and_retains_suffix() {
        assert_eq!(
            decode_unsigned_leb128(&[0xe5, 0x8e, 0x26, 5]),
            Some((624_485, 3))
        );
    }

    #[test]
    fn rejects_redundant_overflowing_or_unterminated_encodings() {
        assert_eq!(
            [
                decode_unsigned_leb128(&[0x80, 0]),
                decode_unsigned_leb128(&[255; 10]),
                decode_unsigned_leb128(&[0x80])
            ],
            [None, None, None]
        );
    }

    #[test]
    fn decodes_largest_unsigned_value() {
        assert_eq!(
            decode_unsigned_leb128(&[255, 255, 255, 255, 255, 255, 255, 255, 255, 1]),
            Some((u64::MAX, 10))
        );
    }
}
