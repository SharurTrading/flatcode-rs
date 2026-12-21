//! Read a unique-key map from nonblank line-oriented key-value settings.

/// Read a unique-key map from nonblank line-oriented key-value settings.
///
/// Lines split at the first separator; key and value outer whitespace is trimmed; empty and repeated keys are rejected.
#[must_use]
pub fn parse_key_value_lines(
    text: &str,
    separator: char,
) -> Option<std::collections::BTreeMap<&str, &str>> {
    if separator == '\n' || separator == '\r' {
        return None;
    }
    let mut result = std::collections::BTreeMap::new();
    for line in text.lines() {
        if line.trim().is_empty() {
            continue;
        }
        let (key, value) = line.split_once(separator)?;
        let key = key.trim();
        if key.is_empty() || result.insert(key, value.trim()).is_some() {
            return None;
        }
    }
    Some(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preserves_separator_inside_value() {
        assert_eq!(
            parse_key_value_lines(" host = one=two\n mode=fast\n", '='),
            Some(std::collections::BTreeMap::from([
                ("host", "one=two"),
                ("mode", "fast")
            ]))
        );
    }

    #[test]
    fn rejects_duplicate_and_missing_keys() {
        assert_eq!(
            [
                parse_key_value_lines("a=1\na=2", '='),
                parse_key_value_lines("bad", '=')
            ],
            [None, None]
        );
    }
}
