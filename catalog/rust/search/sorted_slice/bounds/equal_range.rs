//! Ranges of equal elements in sorted slices.

use std::{error::Error, fmt, ops::Range};

/// The supplied slice is not sorted in nondecreasing order.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct UnsortedInput;

impl fmt::Display for UnsortedInput {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("input is not sorted in nondecreasing order")
    }
}

impl Error for UnsortedInput {}

/// Returns the half-open range containing every occurrence of `needle`.
///
/// When the needle is absent, returns an empty range at its insertion position.
/// An empty slice returns `0..0`. Comparisons use the type's `Ord` implementation.
///
/// # Errors
///
/// Returns [`UnsortedInput`] if the slice is not sorted in nondecreasing order.
pub fn equal_range<T: Ord>(items: &[T], needle: &T) -> Result<Range<usize>, UnsortedInput> {
    if !items.is_sorted() {
        return Err(UnsortedInput);
    }
    let start = items.partition_point(|item| item < needle);
    let end = items.partition_point(|item| item <= needle);
    Ok(start..end)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn returns_full_matching_span_or_empty_insertion_range() {
        let items = [1, 3, 3, 5, 5];
        assert_eq!(equal_range(&items, &0), Ok(0..0));
        assert_eq!(equal_range(&items, &1), Ok(0..1));
        assert_eq!(equal_range(&items, &2), Ok(1..1));
        assert_eq!(equal_range(&items, &3), Ok(1..3));
        assert_eq!(equal_range(&items, &4), Ok(3..3));
        assert_eq!(equal_range(&items, &5), Ok(3..5));
        assert_eq!(equal_range(&items, &6), Ok(5..5));
        assert_eq!(equal_range(&[], &3), Ok(0..0));
        assert_eq!(equal_range(&[3, 3, 3], &3), Ok(0..3));
    }

    #[test]
    fn rejects_unsorted_items() {
        assert_eq!(equal_range(&[1, 3, 2], &3), Err(UnsortedInput));
    }

    #[test]
    fn supports_string_items() {
        assert_eq!(equal_range(&["ant", "bee", "bee"], &"bee"), Ok(1..3));
    }
}
