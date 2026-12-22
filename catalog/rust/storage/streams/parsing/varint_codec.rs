//! Encode and decode canonical unsigned LEB128 varints.

use std::fmt;

/// A varint could not be decoded.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VarintError {
    /// Input ended before a terminating byte.
    Incomplete,
    /// The encoding needs more than the 64 available bits.
    Overflow,
    /// The encoding is longer than the canonical form of its value.
    NonCanonical,
}

impl fmt::Display for VarintError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Incomplete => formatter.write_str("varint input ended early"),
            Self::Overflow => formatter.write_str("varint overflows u64"),
            Self::NonCanonical => formatter.write_str("varint is not in canonical form"),
        }
    }
}

impl std::error::Error for VarintError {}

/// Append the canonical LEB128 encoding of `value` to `out`.
pub fn encode_u64_varint(value: u64, out: &mut Vec<u8>) {
    let mut remaining = value;
    loop {
        let mut byte = u8::try_from(remaining & 0x7F).unwrap_or(0);
        remaining >>= 7;
        if remaining > 0 {
            byte |= 0x80;
        }
        out.push(byte);
        if remaining == 0 {
            break;
        }
    }
}

/// Return the byte length of the canonical encoding of `value`.
#[must_use]
pub fn encoded_len(value: u64) -> usize {
    let mut remaining = value;
    let mut length = 1_usize;
    while remaining >= 0x80 {
        remaining >>= 7;
        length = length.saturating_add(1);
    }
    length
}

/// Decode one canonical LEB128 varint from the front of `input`.
///
/// Returns the value and the number of bytes consumed; any trailing
/// bytes are left to the caller.
///
/// # Errors
/// Returns `Incomplete` for empty input or a continuation bit at the
/// end, `Overflow` when the encoding exceeds 64 bits (a tenth byte
/// above 1 or carrying a continuation bit), and `NonCanonical` when a
/// multi-byte encoding ends in a zero group, such as `[0x80, 0x00]`.
pub fn decode_u64_varint(input: &[u8]) -> Result<(u64, usize), VarintError> {
    let mut value = 0_u64;
    let mut shift = 0_u32;
    for (index, &byte) in input.iter().enumerate() {
        if index == 9 && byte > 1 {
            return Err(VarintError::Overflow);
        }
        let group = u64::from(byte & 0x7F);
        value |= group << shift;
        if byte & 0x80 == 0 {
            if index > 0 && group == 0 {
                return Err(VarintError::NonCanonical);
            }
            return Ok((value, index.saturating_add(1)));
        }
        shift = shift.saturating_add(7);
    }
    Err(VarintError::Incomplete)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn encoded(value: u64) -> Vec<u8> {
        let mut out = Vec::new();
        encode_u64_varint(value, &mut out);
        out
    }

    #[test]
    fn encodes_small_values_in_one_byte() {
        assert_eq!(encoded(0), [0x00]);
        assert_eq!(encoded(1), [0x01]);
        assert_eq!(encoded(127), [0x7F]);
        assert_eq!(decode_u64_varint(&[0x00]), Ok((0, 1)));
        assert_eq!(decode_u64_varint(&[0x7F]), Ok((127, 1)));
    }

    #[test]
    fn encodes_boundary_values_with_exact_bytes() {
        assert_eq!(encoded(128), [0x80, 0x01]);
        assert_eq!(encoded(300), [0xAC, 0x02]);
        assert_eq!(encoded(16_384), [0x80, 0x80, 0x01]);
        assert_eq!(decode_u64_varint(&[0x80, 0x01]), Ok((128, 2)));
        assert_eq!(decode_u64_varint(&[0xAC, 0x02]), Ok((300, 2)));
        assert_eq!(decode_u64_varint(&[0x80, 0x80, 0x01]), Ok((16_384, 3)));
    }

    #[test]
    fn round_trips_u64_max_in_ten_bytes() {
        let bytes = encoded(u64::MAX);
        assert_eq!(
            bytes,
            [0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0x01]
        );
        assert_eq!(decode_u64_varint(&bytes), Ok((u64::MAX, 10)));
    }

    #[test]
    fn encoded_len_matches_actual_encoding() {
        for (value, length) in [
            (0_u64, 1_usize),
            (127, 1),
            (128, 2),
            (300, 2),
            (16_384, 3),
            (u64::MAX, 10),
        ] {
            assert_eq!(encoded_len(value), length);
            assert_eq!(encoded(value).len(), length);
        }
    }

    #[test]
    fn encode_appends_without_touching_existing_bytes() {
        let mut out = vec![9_u8, 9];
        encode_u64_varint(1, &mut out);
        encode_u64_varint(300, &mut out);
        assert_eq!(out, [9, 9, 0x01, 0xAC, 0x02]);
    }

    #[test]
    fn decode_reports_consumed_len_and_leaves_trailing_bytes() {
        assert_eq!(decode_u64_varint(&[0xAC, 0x02, 0x09, 0x09]), Ok((300, 2)));
        assert_eq!(decode_u64_varint(&[0x01, 0x02]), Ok((1, 1)));
    }

    #[test]
    fn empty_and_unterminated_input_are_incomplete() {
        assert_eq!(decode_u64_varint(&[]), Err(VarintError::Incomplete));
        assert_eq!(decode_u64_varint(&[0x80]), Err(VarintError::Incomplete));
        assert_eq!(
            decode_u64_varint(&[0xFF, 0xFF]),
            Err(VarintError::Incomplete)
        );
    }

    #[test]
    fn tenth_byte_above_one_or_continuing_overflows() {
        assert_eq!(
            decode_u64_varint(&[0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0x02]),
            Err(VarintError::Overflow)
        );
        assert_eq!(
            decode_u64_varint(&[
                0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x80, 0x01
            ]),
            Err(VarintError::Overflow)
        );
    }

    #[test]
    fn overlong_encodings_are_non_canonical() {
        assert_eq!(
            decode_u64_varint(&[0x80, 0x00]),
            Err(VarintError::NonCanonical)
        );
        assert_eq!(
            decode_u64_varint(&[0x81, 0x80, 0x00]),
            Err(VarintError::NonCanonical)
        );
        assert_eq!(
            decode_u64_varint(&[0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0x00]),
            Err(VarintError::NonCanonical)
        );
    }
}
