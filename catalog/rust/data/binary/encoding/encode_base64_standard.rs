//! Encode bytes with the standard Base64 alphabet and canonical terminal padding.

/// Encode bytes with the standard Base64 alphabet and canonical terminal padding.
///
/// Output character ceiling is checked before allocation; no whitespace or URL-specific alphabet is emitted.
#[must_use]
pub fn encode_base64_standard(bytes: &[u8], max_chars: usize) -> Option<String> {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let length = bytes.len().div_ceil(3).checked_mul(4)?;
    if length > max_chars {
        return None;
    }
    let mut result = String::new();
    result.try_reserve_exact(length).ok()?;
    for chunk in bytes.chunks(3) {
        let first = chunk[0];
        let second = chunk.get(1).copied().unwrap_or(0);
        let third = chunk.get(2).copied().unwrap_or(0);
        for index in [first >> 2, (first & 3) << 4 | second >> 4] {
            result.push(char::from(ALPHABET[usize::from(index)]));
        }
        if chunk.len() >= 2 {
            result.push(char::from(
                ALPHABET[usize::from((second & 15) << 2 | third >> 6)],
            ));
        } else {
            result.push('=');
        }
        if chunk.len() == 3 {
            result.push(char::from(ALPHABET[usize::from(third & 63)]));
        } else {
            result.push('=');
        }
    }
    Some(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_full_and_partial_groups() {
        assert_eq!(
            [
                encode_base64_standard(b"f", 4),
                encode_base64_standard(b"fo", 4),
                encode_base64_standard(b"foo", 4)
            ],
            [
                Some("Zg==".to_owned()),
                Some("Zm8=".to_owned()),
                Some("Zm9v".to_owned())
            ]
        );
    }

    #[test]
    fn preserves_binary_octets() {
        assert_eq!(
            encode_base64_standard(&[0xfb, 0xff, 0xff], 4),
            Some("+///".to_owned())
        );
    }

    #[test]
    fn rejects_excessive_output() {
        assert_eq!(encode_base64_standard(b"abcd", 7), None);
    }
}
