//! Decode an even-length ASCII hexadecimal string into bytes.

/// Decode an even-length ASCII hexadecimal string into bytes.
///
/// Accepts either letter case; rejects odd length, whitespace and nonhexadecimal characters.
#[must_use]
pub fn decode_hex_bytes(text: &str) -> Option<Vec<u8>> {
    let (chunks, remainder) = text.as_bytes().as_chunks::<2>();
    if !remainder.is_empty() {
        return None;
    }
    chunks
        .iter()
        .map(|pair| {
            let high = char::from(pair[0]).to_digit(16)?;
            let low = char::from(pair[1]).to_digit(16)?;
            u8::try_from(high << 4 | low).ok()
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_mixed_case_pairs() {
        assert_eq!(decode_hex_bytes("0aFF10"), Some(vec![10, 255, 16]));
    }

    #[test]
    fn rejects_odd_length_and_invalid_digits() {
        assert_eq!(
            [decode_hex_bytes("1"), decode_hex_bytes("0g")],
            [None, None]
        );
    }
}
