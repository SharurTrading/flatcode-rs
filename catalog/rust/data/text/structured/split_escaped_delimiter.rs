//! Split text at delimiters that are not escaped, removing escape markers.

/// Split text at delimiters that are not escaped, removing escape markers.
///
/// Escape quotes the next character; delimiter and escape must differ; trailing escape is malformed.
#[must_use]
pub fn split_escaped_delimiter(input: &str, delimiter: char, escape: char) -> Option<Vec<String>> {
    if delimiter == escape {
        return None;
    }
    let mut fields = vec![String::new()];
    let mut escaped = false;
    for ch in input.chars() {
        if escaped {
            fields.last_mut()?.push(ch);
            escaped = false;
        } else if ch == escape {
            escaped = true;
        } else if ch == delimiter {
            fields.push(String::new());
        } else {
            fields.last_mut()?.push(ch);
        }
    }
    (!escaped).then_some(fields)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preserves_escaped_delimiter_and_empty_fields() {
        assert_eq!(
            split_escaped_delimiter(r"a\,b,,c", ',', '\\'),
            Some(vec!["a,b".to_owned(), String::new(), "c".to_owned()])
        );
    }

    #[test]
    fn rejects_dangling_escape() {
        assert_eq!(split_escaped_delimiter("x\\", ',', '\\'), None);
    }
}
