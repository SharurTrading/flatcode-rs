//! COBS (Consistent Overhead Byte Stuffing) encoding and decoding.

use std::error::Error;
use std::fmt;

/// A failed COBS decode.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CobsError {
    /// The encoded input was empty; even an empty payload encodes to `[0x01]`.
    EmptyInput,
    /// The encoded input contains a zero byte, which valid COBS output never does.
    ContainsZero,
    /// A code byte promises more data bytes than remain in the input.
    TruncatedBlock,
}

impl fmt::Display for CobsError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let message = match self {
            Self::EmptyInput => "COBS input is empty",
            Self::ContainsZero => "COBS input contains a zero byte",
            Self::TruncatedBlock => "COBS block is truncated",
        };
        formatter.write_str(message)
    }
}

impl Error for CobsError {}

/// Appends the COBS encoding of `input` to `out`, without a trailing zero delimiter.
///
/// The encoding contains no zero bytes; a caller that frames messages with a zero
/// delimiter appends that byte itself. Empty input encodes to `[0x01]`. A run of 254
/// non-zero bytes uses code `0xFF` with no implicit zero after it.
pub fn cobs_encode(input: &[u8], out: &mut Vec<u8>) {
    let mut index = 0_usize;
    loop {
        // Reserve the code byte, then fill one block of at most 254 non-zero bytes.
        let code_index = out.len();
        out.push(0);
        let mut code: u8 = 1;
        let mut ended_on_zero = false;
        loop {
            let Some(&byte) = input.get(index) else {
                out[code_index] = code;
                return;
            };
            index = index.saturating_add(1);
            if byte == 0 {
                ended_on_zero = true;
                break;
            }
            out.push(byte);
            code = code.saturating_add(1);
            if code == 0xFF {
                break;
            }
        }
        out[code_index] = code;
        // A full 0xFF block at the very end takes no trailing empty block.
        if !ended_on_zero && index >= input.len() {
            return;
        }
    }
}

/// Decodes COBS-encoded bytes produced by [`cobs_encode`] (no zero delimiter included).
///
/// # Errors
///
/// Returns [`CobsError::EmptyInput`] for empty input, [`CobsError::ContainsZero`] when
/// any input byte is zero, and [`CobsError::TruncatedBlock`] when a code byte promises
/// more data than remains.
pub fn cobs_decode(input: &[u8]) -> Result<Vec<u8>, CobsError> {
    if input.is_empty() {
        return Err(CobsError::EmptyInput);
    }
    if input.contains(&0) {
        return Err(CobsError::ContainsZero);
    }
    let mut out = Vec::new();
    let mut index = 0_usize;
    while index < input.len() {
        let code = usize::from(input[index]);
        index = index.saturating_add(1);
        let data_len = code.saturating_sub(1);
        let end = index
            .checked_add(data_len)
            .ok_or(CobsError::TruncatedBlock)?;
        if end > input.len() {
            return Err(CobsError::TruncatedBlock);
        }
        out.extend_from_slice(&input[index..end]);
        index = end;
        if code < 0xFF && index < input.len() {
            out.push(0);
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn encode(input: &[u8]) -> Vec<u8> {
        let mut out = Vec::new();
        cobs_encode(input, &mut out);
        out
    }

    #[test]
    fn golden_empty_and_zero_inputs() {
        assert_eq!(encode(&[]), [0x01]);
        assert_eq!(encode(&[0x00]), [0x01, 0x01]);
        assert_eq!(encode(&[0x00, 0x00]), [0x01, 0x01, 0x01]);
    }

    #[test]
    fn golden_mixed_input_with_embedded_zero() {
        assert_eq!(
            encode(&[0x11, 0x22, 0x00, 0x33]),
            [0x03, 0x11, 0x22, 0x02, 0x33]
        );
        assert_eq!(
            encode(&[0x11, 0x22, 0x33, 0x44]),
            [0x05, 0x11, 0x22, 0x33, 0x44]
        );
    }

    #[test]
    fn golden_full_254_byte_block_uses_ff_without_implicit_zero() {
        let mut expected = vec![0xFF];
        expected.extend_from_slice(&[0xAA; 254]);
        assert_eq!(encode(&[0xAA; 254]), expected);
    }

    #[test]
    fn golden_255_byte_run_splits_after_full_block() {
        let mut expected = vec![0xFF];
        expected.extend_from_slice(&[0xAA; 254]);
        expected.extend_from_slice(&[0x02, 0xAA]);
        assert_eq!(encode(&[0xAA; 255]), expected);
    }

    #[test]
    fn trailing_zero_gets_a_final_empty_block() {
        assert_eq!(encode(&[0x41, 0x00]), [0x02, 0x41, 0x01]);
    }

    #[test]
    fn decode_rejects_empty_zero_containing_and_truncated_input() {
        assert_eq!(cobs_decode(&[]), Err(CobsError::EmptyInput));
        assert_eq!(
            cobs_decode(&[0x02, 0x41, 0x00]),
            Err(CobsError::ContainsZero)
        );
        assert_eq!(cobs_decode(&[0x05, 0x41]), Err(CobsError::TruncatedBlock));
        assert_eq!(
            CobsError::TruncatedBlock.to_string(),
            "COBS block is truncated"
        );
    }

    #[test]
    fn roundtrips_through_golden_vectors() {
        let cases: [&[u8]; 6] = [
            &[],
            &[0x00],
            &[0x11, 0x22, 0x00, 0x33],
            &[0x41, 0x00],
            &[0x01, 0x02, 0x03],
            &[0xFF, 0x00, 0xFF],
        ];
        for case in cases {
            assert_eq!(
                cobs_decode(&encode(case)).expect("decode own encoding"),
                case
            );
        }
        let long = [0xAA; 300];
        assert_eq!(
            cobs_decode(&encode(&long)).expect("decode long run"),
            long.to_vec()
        );
        assert_eq!(
            cobs_decode(&[0x03, 0x11, 0x22, 0x02, 0x33]).expect("decode golden bytes"),
            [0x11, 0x22, 0x00, 0x33]
        );
    }
}
