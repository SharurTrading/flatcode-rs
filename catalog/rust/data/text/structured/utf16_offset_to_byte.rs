//! Convert a UTF-16 code-unit boundary into a Rust UTF-8 byte boundary.

/// Convert a UTF-16 code-unit boundary into a Rust UTF-8 byte boundary.
///
/// Rejects positions inside a surrogate pair and offsets past the string.
#[must_use]
pub fn utf16_offset_to_byte(text: &str, utf16_units: usize) -> Option<usize> {
    let mut units = 0_usize;
    for (index, ch) in text.char_indices() {
        if units == utf16_units {
            return Some(index);
        }
        units = units.checked_add(ch.len_utf16())?;
        if units > utf16_units {
            return None;
        }
    }
    (units == utf16_units).then_some(text.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_after_supplementary_character() {
        assert_eq!(utf16_offset_to_byte("a😀z", 3), Some(5));
    }

    #[test]
    fn rejects_half_surrogate() {
        assert_eq!(utf16_offset_to_byte("😀", 1), None);
    }

    #[test]
    fn includes_the_end_boundary_and_rejects_larger_offsets() {
        assert_eq!(utf16_offset_to_byte("😀", 2), Some(4));
        assert_eq!(utf16_offset_to_byte("😀", 3), None);
        assert_eq!(utf16_offset_to_byte("", 0), Some(0));
    }
}
