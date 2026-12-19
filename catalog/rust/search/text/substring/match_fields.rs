//! Case insensitive substring in separate fields.

/// Search a title or description without crossing field boundaries.
/// Lowercase each Unicode scalar. Trim the query. A blank query matches everything, including no fields.
#[must_use]
pub fn match_fields<'a>(fields: impl IntoIterator<Item = &'a str>, query: &str) -> bool {
    let needle: String = query.trim().chars().flat_map(char::to_lowercase).collect();
    needle.is_empty()
        || fields.into_iter().any(|field| {
            field
                .chars()
                .flat_map(char::to_lowercase)
                .collect::<String>()
                .contains(&needle)
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_inside_either_field_without_joining_them() {
        assert!(match_fields(["album", "CAFÉ"], " fé "));
        assert!(!match_fields(["sun", "set"], "sunset"));
        assert!(!match_fields(["sun", "set"], "sun set"));
    }

    #[test]
    fn blank_query_keeps_even_records_without_searchable_text() {
        assert!(match_fields([], " \t"));
        assert!(!match_fields([], "missing"));
    }
}
