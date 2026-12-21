//! Segment ASCII identifier words at separators, digit boundaries and embedded capitalization.

/// Segment ASCII identifier words at separators, digit boundaries and embedded capitalization.
///
/// Case boundaries use ASCII letters; transitions into or out of ASCII digits always split words. Acronym boundaries split before the last ASCII capital followed by lowercase.
#[must_use]
pub fn case_style_words(text: &str) -> Vec<&str> {
    let mut output = Vec::new();
    let mut start = None;
    let mut previous: Option<char> = None;
    let mut chars = text.char_indices().peekable();
    while let Some((index, current)) = chars.next() {
        if current == '_' || current == '-' || current.is_ascii_whitespace() {
            if let Some(start) = start.take() {
                output.push(&text[start..index]);
            }
            previous = None;
            continue;
        }
        if let Some(prior) = previous {
            let next_lower = chars.peek().is_some_and(|(_, ch)| ch.is_ascii_lowercase());
            if (prior.is_ascii_lowercase() && current.is_ascii_uppercase())
                || (prior.is_ascii_uppercase() && current.is_ascii_uppercase() && next_lower)
                || (prior.is_ascii_digit() != current.is_ascii_digit())
            {
                if let Some(start) = start {
                    output.push(&text[start..index]);
                }
                start = Some(index);
            }
        }
        start.get_or_insert(index);
        previous = Some(current);
    }
    if let Some(start) = start {
        output.push(&text[start..]);
    }
    output
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_acronym_camel_case_and_digits() {
        assert_eq!(
            case_style_words("HTTPServer2Port"),
            vec!["HTTP", "Server", "2", "Port"]
        );
    }

    #[test]
    fn ignores_repeated_separators() {
        assert_eq!(case_style_words("__some--name"), vec!["some", "name"]);
    }
}
