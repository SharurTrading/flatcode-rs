//! Return the longest UTF-8 prefix not exceeding a byte budget.

/// Return the longest UTF-8 prefix not exceeding a byte budget.
///
/// Truncation is on scalar boundaries and may split a grapheme cluster.
// Zero is a character boundary, so decrementing stops before underflow.
#[allow(clippy::arithmetic_side_effects)]
#[must_use]
pub fn truncate_utf8_bytes(text: &str, budget: usize) -> &str {
    let mut end = budget.min(text.len());
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    &text[..end]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_complete_utf8_scalars() {
        assert_eq!(truncate_utf8_bytes("aé日", 4), "aé");
    }

    #[test]
    fn handles_budget_beyond_end() {
        assert_eq!(truncate_utf8_bytes("é", 20), "é");
    }
}
