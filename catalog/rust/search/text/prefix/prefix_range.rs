//! Prefix matching in lexicographically sorted strings.

use std::{error::Error, fmt, ops::Range};

/// The supplied strings are not sorted in nondecreasing lexicographic order.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct UnsortedInput;

impl fmt::Display for UnsortedInput {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("input is not sorted in nondecreasing lexicographic order")
    }
}

impl Error for UnsortedInput {}

/// Returns the half-open range of strings that start with `prefix`.
///
/// Accepts strings by their `str` view, including `String` and `&str` items.
/// Ordering and matching use exact, case-sensitive UTF-8 string comparisons,
/// without normalization. An empty prefix matches every string. If no string
/// matches, returns an empty range at the prefix's insertion position.
///
/// # Errors
///
/// Returns [`UnsortedInput`] if the input strings are not sorted according to
/// `str`'s lexicographic order.
pub fn prefix_range<S: AsRef<str>>(
    items: &[S],
    prefix: &str,
) -> Result<Range<usize>, UnsortedInput> {
    if !items.is_sorted_by(|left, right| left.as_ref() <= right.as_ref()) {
        return Err(UnsortedInput);
    }
    let start = items.partition_point(|item| item.as_ref() < prefix);
    let end = items.partition_point(|item| {
        let text = item.as_ref();
        text < prefix || text.starts_with(prefix)
    });
    Ok(start..end)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn returns_matching_case_sensitive_prefix_span_or_insertion_range() {
        let items = [
            "", "Apple", "ape", "app", "app", "apple", "bat", "é", "éclair",
        ];
        assert_eq!(prefix_range(&items, "app"), Ok(3..6));
        assert_eq!(prefix_range(&items, "A"), Ok(1..2));
        assert_eq!(prefix_range(&items, "é"), Ok(7..9));
        assert_eq!(prefix_range(&items, "e\u{301}"), Ok(7..7));
        assert_eq!(prefix_range(&items, ""), Ok(0..items.len()));
        assert_eq!(prefix_range(&items, "apricot"), Ok(6..6));
        assert_eq!(prefix_range(&items, "!"), Ok(1..1));
        assert_eq!(prefix_range(&items, "🎉"), Ok(9..9));
        assert_eq!(prefix_range::<&str>(&[], "app"), Ok(0..0));
    }

    #[test]
    fn rejects_unsorted_input_even_for_empty_prefix() {
        assert_eq!(prefix_range(&["bat", "apple"], ""), Err(UnsortedInput));
    }

    #[test]
    fn supports_owned_strings() {
        let owned = [String::from("a"), String::from("ab"), String::from("b")];
        assert_eq!(prefix_range(&owned, "a"), Ok(0..2));
    }
}
