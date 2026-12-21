//! Extract consecutive low-order unsigned fields from a word and reject unexpected high bits.

/// Extract consecutive low-order unsigned fields from a word and reject unexpected high bits.
///
/// Widths are nonzero and total at most 64; unused high bits must be zero.
// Cumulative field width is at most 64; the full-width case avoids shifting by 64.
#[allow(clippy::arithmetic_side_effects)]
#[must_use]
pub fn unpack_bit_fields(word: u64, widths: &[u8]) -> Option<Vec<u64>> {
    let mut remaining = word;
    let mut position = 0_u32;
    if widths.len() > u64::BITS as usize {
        return None;
    }
    let mut fields = Vec::with_capacity(widths.len());
    for &width in widths {
        let width = u32::from(width);
        if width == 0 || width > 64 - position {
            return None;
        }
        if width == 64 {
            fields.push(remaining);
            remaining = 0;
        } else {
            fields.push(remaining & ((1_u64 << width) - 1));
            remaining >>= width;
        }
        position += width;
    }
    (remaining == 0).then_some(fields)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_fields_in_order() {
        assert_eq!(unpack_bit_fields(21, &[3, 2]), Some(vec![5, 2]));
    }

    #[test]
    fn rejects_high_bits_and_invalid_width() {
        assert_eq!(
            [unpack_bit_fields(32, &[5]), unpack_bit_fields(0, &[65])],
            [None, None]
        );
    }

    #[test]
    fn decodes_full_width() {
        assert_eq!(unpack_bit_fields(u64::MAX, &[64]), Some(vec![u64::MAX]));
    }

    #[test]
    fn rejects_more_fields_than_the_word_can_hold() {
        assert_eq!(unpack_bit_fields(0, &[1; 65]), None);
    }
}
