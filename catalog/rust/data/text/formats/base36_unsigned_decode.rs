//! Decode unsigned base-36 ASCII digits with checked accumulation.

/// Decode unsigned base-36 ASCII digits with checked accumulation.
///
/// Accepts upper and lower case letters; empty text, signs and whitespace are invalid.
#[must_use]
pub fn base36_unsigned_decode(text: &str) -> Option<u64> {
    if text.is_empty() {
        return None;
    }
    text.bytes().try_fold(0_u64, |value, byte| {
        let digit = char::from(byte).to_digit(36)?;
        value.checked_mul(36)?.checked_add(u64::from(digit))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_letters_case_insensitively() {
        assert_eq!(base36_unsigned_decode("Zz"), Some(1295));
    }

    #[test]
    fn rejects_invalid_and_overflowing_identifiers() {
        assert_eq!(
            [
                base36_unsigned_decode("-z"),
                base36_unsigned_decode("ZZZZZZZZZZZZZZZZZZ")
            ],
            [None, None]
        );
    }
}
