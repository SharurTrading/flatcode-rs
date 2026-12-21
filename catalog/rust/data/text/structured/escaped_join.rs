//! Join nonempty collections of fields while escaping literal separators and escape markers.

/// Join nonempty collections of fields while escaping literal separators and escape markers.
///
/// Delimiter and escape must differ; empty field collection is rejected because it is ambiguous with one empty field.
#[must_use]
pub fn escaped_join(fields: &[&str], delimiter: char, escape: char) -> Option<String> {
    if delimiter == escape || fields.is_empty() {
        return None;
    }
    let mut result = String::new();
    for (index, field) in fields.iter().enumerate() {
        if index != 0 {
            result.push(delimiter);
        }
        for ch in field.chars() {
            if ch == delimiter || ch == escape {
                result.push(escape);
            }
            result.push(ch);
        }
    }
    Some(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escapes_literal_separators_and_escape_markers() {
        assert_eq!(
            escaped_join(&["a,b", "c\\d", ""], ',', '\\'),
            Some(r"a\,b,c\\d,".to_owned())
        );
    }

    #[test]
    fn rejects_ambiguous_empty_collection() {
        assert_eq!(escaped_join(&[], ',', '\\'), None);
    }
}
