//! Match an entire string against a simple wildcard pattern with star and question-mark semantics.

/// Match an entire string against a simple wildcard pattern with star and question-mark semantics.
///
/// Star matches zero or more Unicode scalars, question mark exactly one scalar, and all other characters literally; caller bounds DP cells.
#[must_use]
pub fn wildcard_scalar_match(pattern: &str, text: &str, max_cells: usize) -> Option<bool> {
    let width = text.chars().count().checked_add(1)?;
    let height = pattern.chars().count().checked_add(1)?;
    if width.checked_mul(height)? > max_cells {
        return None;
    }
    let mut prior = Vec::new();
    prior.try_reserve_exact(width).ok()?;
    prior.resize(width, false);
    let mut current = Vec::new();
    current.try_reserve_exact(width).ok()?;
    current.resize(width, false);
    prior[0] = true;
    for token in pattern.chars() {
        current[0] = token == '*' && prior[0];
        for (index, character) in text.chars().enumerate() {
            let end = index.checked_add(1)?;
            current[end] = match token {
                '*' => prior[end] || current[index],
                '?' => prior[index],
                literal => prior[index] && literal == character,
            };
        }
        std::mem::swap(&mut prior, &mut current);
    }
    prior.last().copied()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matches_unicode_scalar_and_arbitrary_star() {
        assert_eq!(
            [
                wildcard_scalar_match("a?*z", "a日xxz", 30),
                wildcard_scalar_match("a?z", "a日z", 20)
            ],
            [Some(true), Some(true)]
        );
    }

    #[test]
    fn requires_entire_text_match() {
        assert_eq!(wildcard_scalar_match("ab", "zab", 16), Some(false));
    }

    #[test]
    fn rejects_excessive_match_table() {
        assert_eq!(wildcard_scalar_match("abc", "xyz", 15), None);
        assert_eq!(wildcard_scalar_match("?", "日", 3), None);
        assert_eq!(wildcard_scalar_match("?", "日", 4), Some(true));
        assert_eq!(wildcard_scalar_match("", "", 0), None);
        assert_eq!(wildcard_scalar_match("", "", 1), Some(true));
    }
}
