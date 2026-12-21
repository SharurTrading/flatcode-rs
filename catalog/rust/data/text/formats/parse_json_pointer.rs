//! Parse a JSON Pointer into decoded path tokens.

/// Parse a JSON Pointer into decoded path tokens.
///
/// An empty pointer references the root; nonempty pointers must begin with slash; only ~0 and ~1 escapes are defined.
#[must_use]
pub fn parse_json_pointer(pointer: &str) -> Option<Vec<String>> {
    if pointer.is_empty() {
        return Some(Vec::new());
    }
    pointer
        .strip_prefix('/')?
        .split('/')
        .map(crate::decode_json_pointer_token::decode_json_pointer_token)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preserves_empty_segments_and_decodes_escapes() {
        assert_eq!(
            parse_json_pointer("/a~1b//~0"),
            Some(vec!["a/b".to_owned(), String::new(), "~".to_owned()])
        );
    }

    #[test]
    fn distinguishes_root_and_invalid_reference() {
        assert_eq!(
            [parse_json_pointer(""), parse_json_pointer("abc")],
            [Some(vec![]), None]
        );
    }
}
