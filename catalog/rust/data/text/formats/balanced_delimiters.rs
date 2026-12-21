//! Validate nested delimiters against caller-configured opening and closing pairs.

/// Validate nested delimiters against caller-configured opening and closing pairs.
///
/// All opening and closing scalars must be distinct; non-delimiter characters are ignored.
#[must_use]
pub fn balanced_delimiters(text: &str, pairs: &[(char, char)]) -> Option<bool> {
    let mut opening = std::collections::BTreeMap::new();
    let mut closing = std::collections::BTreeSet::new();
    for &(open, close) in pairs {
        if opening.insert(open, close).is_some() || !closing.insert(close) {
            return None;
        }
    }
    if opening.keys().any(|open| closing.contains(open)) {
        return None;
    }
    let mut expected = Vec::new();
    for ch in text.chars() {
        if let Some(&close) = opening.get(&ch) {
            expected.push(close);
        } else if closing.contains(&ch) && expected.pop() != Some(ch) {
            return Some(false);
        }
    }
    Some(expected.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_proper_nesting() {
        assert_eq!(
            [
                balanced_delimiters("([x])", &[('(', ')'), ('[', ']')]),
                balanced_delimiters("([)]", &[('(', ')'), ('[', ']')])
            ],
            [Some(true), Some(false)]
        );
    }

    #[test]
    fn rejects_ambiguous_delimiter_configuration() {
        assert_eq!(balanced_delimiters("x", &[('x', 'y'), ('y', 'z')]), None);
    }
}
