//! Shorten long text with an ellipsis between two UTF-8-safe fragments.

/// Shorten long text with an ellipsis between two UTF-8-safe fragments.
///
/// Uses ASCII three-dot marker; budgets below three produce empty output when truncation is necessary.
// The marker budget is checked and both scans stop at a character boundary.
#[allow(clippy::arithmetic_side_effects)]
#[must_use]
pub fn truncate_middle_utf8(text: &str, byte_budget: usize) -> String {
    if text.len() <= byte_budget {
        return text.into();
    }
    if byte_budget < 3 {
        return String::new();
    }
    let prefix_budget = (byte_budget - 3).div_ceil(2);
    let mut prefix_end = prefix_budget;
    while !text.is_char_boundary(prefix_end) {
        prefix_end -= 1;
    }
    let mut suffix_start = text.len() - (byte_budget - 3 - prefix_budget);
    while !text.is_char_boundary(suffix_start) {
        suffix_start += 1;
    }
    format!("{}...{}", &text[..prefix_end], &text[suffix_start..])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_both_ends() {
        assert_eq!(truncate_middle_utf8("123456789", 7), "12...89");
    }

    #[test]
    fn avoids_cutting_unicode() {
        assert_eq!(truncate_middle_utf8("a日中øz", 6), "a...z");
    }
}
