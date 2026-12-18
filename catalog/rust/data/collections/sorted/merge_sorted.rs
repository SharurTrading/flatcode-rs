//! Stable merging of two sorted slices.
//!
//! Merging `[1, 3]` and `[2, 3]` produces references to `[1, 2, 3, 3]`,
//! with the left slice's `3` preceding the right slice's `3`.

use std::{error::Error, fmt};

/// At least one supplied slice is not sorted in nondecreasing order.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct UnsortedInput;

impl fmt::Display for UnsortedInput {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("input is not sorted in nondecreasing order")
    }
}

impl Error for UnsortedInput {}

/// Merges references from both slices in nondecreasing order according to `Ord`.
///
/// Preserves every occurrence and each slice's original order. For equal
/// elements, references from the left slice precede those from the right.
/// An empty slice contributes no elements. The inputs remain borrowed.
///
/// # Errors
///
/// Returns [`UnsortedInput`] if either slice is not sorted in nondecreasing order.
pub fn merge_sorted<'a, T: Ord>(
    mut left: &'a [T],
    mut right: &'a [T],
) -> Result<Vec<&'a T>, UnsortedInput> {
    if !left.is_sorted() || !right.is_sorted() {
        return Err(UnsortedInput);
    }

    let mut merged = Vec::new();
    while let (Some((left_item, left_tail)), Some((right_item, right_tail))) =
        (left.split_first(), right.split_first())
    {
        if left_item <= right_item {
            merged.push(left_item);
            left = left_tail;
        } else {
            merged.push(right_item);
            right = right_tail;
        }
    }
    merged.extend(left);
    merged.extend(right);
    Ok(merged)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn merges_in_order_with_left_items_first_on_ties() {
        let left = [1, 3, 3, 5];
        let right = [2, 3, 3, 4, 6];
        let merged = merge_sorted(&left, &right).expect("both slices are sorted");
        assert_eq!(merged, [&1, &2, &3, &3, &3, &3, &4, &5, &6]);
        assert!(std::ptr::eq(merged[2], std::ptr::from_ref(&left[1])));
        assert!(std::ptr::eq(merged[3], std::ptr::from_ref(&left[2])));
        assert!(std::ptr::eq(merged[4], std::ptr::from_ref(&right[1])));
        assert!(std::ptr::eq(merged[5], std::ptr::from_ref(&right[2])));
        assert_eq!(merge_sorted(&[1, 3], &[2, 3]), Ok(vec![&1, &2, &3, &3]));
    }

    #[test]
    fn empty_input_preserves_the_other_slice() {
        let left = [1, 3, 3, 5];
        let right = [2, 3, 3, 4, 6];
        assert_eq!(merge_sorted(&[], &left), Ok(left.iter().collect()));
        assert_eq!(merge_sorted(&right, &[]), Ok(right.iter().collect()));
        assert_eq!(merge_sorted::<u8>(&[], &[]), Ok(Vec::new()));
    }

    #[test]
    fn rejects_unsorted_input_even_when_the_other_slice_is_empty() {
        let right = [2, 3, 3, 4, 6];
        assert_eq!(merge_sorted(&[3, 2], &right), Err(UnsortedInput));
        assert_eq!(merge_sorted(&[], &[1, 0]), Err(UnsortedInput));
        assert_eq!(merge_sorted(&[1, 0], &[]), Err(UnsortedInput));
        assert_eq!(merge_sorted(&[1, 2], &[3, 2]), Err(UnsortedInput));
    }

    #[test]
    fn borrows_items_from_both_slices() {
        let owned = [String::from("apple"), String::from("pear")];
        let merged = merge_sorted(&owned[..1], &owned[1..]).expect("both slices are sorted");
        assert!(std::ptr::eq(merged[0], std::ptr::from_ref(&owned[0])));
        assert!(std::ptr::eq(merged[1], std::ptr::from_ref(&owned[1])));
    }
}
