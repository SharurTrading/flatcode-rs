//! Decode canonical padded standard Base64 while checking output limits and unused tail bits.

/// Decode canonical padded standard Base64 while checking output limits and unused tail bits.
///
/// Input must be ASCII with length divisible by four, no whitespace and padding only in the final group.
#[must_use]
pub fn decode_base64_standard(text: &str, max_bytes: usize) -> Option<Vec<u8>> {
    fn sextet(byte: u8) -> Option<u8> {
        match byte {
            b'A'..=b'Z' => byte.checked_sub(b'A'),
            b'a'..=b'z' => byte.checked_sub(b'a')?.checked_add(26),
            b'0'..=b'9' => byte.checked_sub(b'0')?.checked_add(52),
            b'+' => Some(62),
            b'/' => Some(63),
            _ => None,
        }
    }
    let (groups, tail) = text.as_bytes().as_chunks::<4>();
    if !tail.is_empty() {
        return None;
    }
    let mut output = Vec::new();
    for (index, &[first, second, third, fourth]) in groups.iter().enumerate() {
        let a = sextet(first)?;
        let b = sextet(second)?;
        let final_group = index.checked_add(1)? == groups.len();
        let mut decoded = [a << 2 | b >> 4, 0, 0];
        let length = if third == b'=' {
            if !final_group || fourth != b'=' || b & 15 != 0 {
                return None;
            }
            1
        } else {
            let c = sextet(third)?;
            decoded[1] = b << 4 | c >> 2;
            if fourth == b'=' {
                if !final_group || c & 3 != 0 {
                    return None;
                }
                2
            } else {
                let d = sextet(fourth)?;
                decoded[2] = c << 6 | d;
                3
            }
        };
        if output.len().checked_add(length)? > max_bytes {
            return None;
        }
        output.extend_from_slice(&decoded[..length]);
    }
    Some(output)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_padded_and_unpadded_full_groups() {
        assert_eq!(
            [
                decode_base64_standard("Zg==", 1),
                decode_base64_standard("Zm8=", 2),
                decode_base64_standard("Zm9v", 3)
            ],
            [
                Some(b"f".to_vec()),
                Some(b"fo".to_vec()),
                Some(b"foo".to_vec())
            ]
        );
    }

    #[test]
    fn rejects_noncanonical_tail_bits() {
        assert_eq!(
            [
                decode_base64_standard("Zh==", 1),
                decode_base64_standard("Zm9=", 2)
            ],
            [None, None]
        );
    }

    #[test]
    fn rejects_misplaced_padding_and_excess_output() {
        assert_eq!(
            [
                decode_base64_standard("Zg==Zm9v", 4),
                decode_base64_standard("Zm9v", 2)
            ],
            [None, None]
        );
    }
}
