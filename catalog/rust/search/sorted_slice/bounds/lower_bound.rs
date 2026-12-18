//! First insertion positions in sorted slices.

use std::{error::Error, fmt};

/// The supplied slice is not sorted in nondecreasing order.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct UnsortedInput;

impl fmt::Display for UnsortedInput {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("input is not sorted in nondecreasing order")
    }
}

impl Error for UnsortedInput {}

/// Returns the index of the first element greater than or equal to `needle`.
///
/// If every element is smaller, returns the slice length. If there are equal
/// elements, returns the index of the first one. An empty slice returns zero.
/// Comparisons use the type's `Ord` implementation.
///
/// # Errors
///
/// Returns [`UnsortedInput`] if the slice is not sorted in nondecreasing order.
pub fn lower_bound<T: Ord>(items: &[T], needle: &T) -> Result<usize, UnsortedInput> {
    if !items.is_sorted() {
        return Err(UnsortedInput);
    }
    Ok(items.partition_point(|item| item < needle))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn returns_first_matching_or_insertion_index() {
        let items = [1, 3, 3, 5];
        assert_eq!(lower_bound(&items, &0), Ok(0));
        assert_eq!(lower_bound(&items, &1), Ok(0));
        assert_eq!(lower_bound(&items, &2), Ok(1));
        assert_eq!(lower_bound(&items, &3), Ok(1));
        assert_eq!(lower_bound(&items, &4), Ok(3));
        assert_eq!(lower_bound(&items, &5), Ok(3));
        assert_eq!(lower_bound(&items, &6), Ok(items.len()));
        assert_eq!(lower_bound(&[], &3), Ok(0));
        assert_eq!(lower_bound(&[3], &3), Ok(0));
    }

    #[test]
    fn rejects_unsorted_items() {
        assert_eq!(lower_bound(&[2, 1, 3], &3), Err(UnsortedInput));
    }

    #[test]
    fn supports_string_items() {
        assert_eq!(lower_bound(&["ant", "bee", "bee"], &"bee"), Ok(1));
    }
}
