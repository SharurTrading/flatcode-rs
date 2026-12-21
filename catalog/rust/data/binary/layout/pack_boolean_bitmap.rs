//! Pack boolean flags into bytes with least-significant-bit-first order and zero padding.

/// Pack boolean flags into bytes with least-significant-bit-first order and zero padding.
///
/// Final byte is padded with zero high bits; empty input produces empty bytes.
// The chunk size bounds each bit position to 0..8.
#[allow(clippy::arithmetic_side_effects)]
#[must_use]
pub fn pack_boolean_bitmap(flags: &[bool]) -> Vec<u8> {
    flags
        .chunks(8)
        .map(|chunk| {
            chunk
                .iter()
                .enumerate()
                .fold(0_u8, |byte, (i, &flag)| byte | (u8::from(flag) << i))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn packs_multiple_bytes_with_zero_padding() {
        assert_eq!(
            pack_boolean_bitmap(&[true, false, true, false, false, false, false, true, true]),
            vec![0x85, 1]
        );
    }

    #[test]
    fn encodes_no_flags_as_no_bytes() {
        assert_eq!(pack_boolean_bitmap(&[]), Vec::<u8>::new());
    }
}
