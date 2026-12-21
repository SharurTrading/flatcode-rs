//! Pack unsigned fields into a word starting at the least significant bit.

/// Pack unsigned fields into a word starting at the least significant bit.
///
/// Each width must be 1 through 64, the sum at most 64, and each value must fit its declared width.
// Each field width is positive and the cumulative width never exceeds 64 bits.
#[allow(clippy::arithmetic_side_effects)]
#[must_use]
pub fn pack_bit_fields(fields: &[(u64, u8)]) -> Option<u64> {
    let mut word = 0_u64;
    let mut position = 0_u32;
    for &(value, width) in fields {
        let width = u32::from(width);
        if width == 0 || width > 64 || width > 64 - position {
            return None;
        }
        if width < 64 && value >= (1_u64 << width) {
            return None;
        }
        word |= value << position;
        position += width;
    }
    Some(word)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn packs_fields_in_declared_order() {
        assert_eq!(pack_bit_fields(&[(5, 3), (2, 2)]), Some(21));
    }

    #[test]
    fn rejects_overflowing_field_and_layout() {
        assert_eq!(
            [
                pack_bit_fields(&[(8, 3)]),
                pack_bit_fields(&[(0, 64), (1, 1)])
            ],
            [None, None]
        );
    }

    #[test]
    fn accepts_full_word() {
        assert_eq!(pack_bit_fields(&[(u64::MAX, 64)]), Some(u64::MAX));
    }
}
