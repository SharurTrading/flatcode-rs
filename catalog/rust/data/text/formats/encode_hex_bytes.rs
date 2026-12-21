//! Encode bytes into canonical two-digit lowercase ASCII hexadecimal text.

/// Encode bytes into canonical two-digit lowercase ASCII hexadecimal text.
///
/// Each byte contributes exactly two characters, retaining leading zeros.
#[must_use]
pub fn encode_hex_bytes(bytes: &[u8]) -> String {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    let mut text = String::new();
    for &byte in bytes {
        text.push(char::from(DIGITS[usize::from(byte >> 4)]));
        text.push(char::from(DIGITS[usize::from(byte & 15)]));
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_leading_zero_nibbles() {
        assert_eq!(encode_hex_bytes(&[0, 2, 0xab, 0xff]), "0002abff");
    }

    #[test]
    fn handles_empty_buffer() {
        assert_eq!(encode_hex_bytes(&[]), String::new());
    }
}
