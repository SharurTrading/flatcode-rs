//! Multiset intersection of two sorted slices.
//!
//! Intersecting `[1, 2, 2, 3]` with `[2, 3, 3]` produces references to
//! `[2, 3]` from the first slice.

use std::{cmp::Ordering, error::Error, fmt};

/// At least one supplied slice is not sorted in nondecreasing order.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct UnsortedInput;

impl fmt::Display for UnsortedInput {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("input is not sorted in nondecreasing order")
    }
}

impl Error for UnsortedInput {}

/// Returns references to the common elements of two sorted slices.
///
/// Matches occurrences one-to-one according to `Ord`, so each value appears
/// the smaller of its two occurrence counts. Equal elements are taken from
/// the left slice in their original order, starting at its first occurrence.
/// Results are in nondecreasing order. Either empty input yields an empty result.
///
/// # Errors
///
/// Returns [`UnsortedInput`] if either slice is not sorted in nondecreasing order.
pub fn intersect_sorted<'a, T: Ord>(
    mut left: &'a [T],
    mut right: &[T],
) -> Result<Vec<&'a T>, UnsortedInput> {
    if !left.is_sorted() || !right.is_sorted() {
        return Err(UnsortedInput);
    }

    let mut common = Vec::new();
    while let (Some((left_item, left_tail)), Some((right_item, right_tail))) =
        (left.split_first(), right.split_first())
    {
        match left_item.cmp(right_item) {
            Ordering::Less => left = left_tail,
            Ordering::Greater => right = right_tail,
            Ordering::Equal => {
                common.push(left_item);
                left = left_tail;
                right = right_tail;
            }
        }
    }
    Ok(common)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn returns_common_items_with_the_smaller_multiplicity() {
        let left = [1, 2, 2, 2, 3, 4, 6];
        let right = [0, 2, 2, 3, 3, 5, 6, 7];
        let common = intersect_sorted(&left, &right).expect("both slices are sorted");
        assert_eq!(common, [&2, &2, &3, &6]);
        assert!(std::ptr::eq(common[0], std::ptr::from_ref(&left[1])));
        assert!(std::ptr::eq(common[1], std::ptr::from_ref(&left[2])));
        assert!(std::ptr::eq(common[2], std::ptr::from_ref(&left[4])));
        assert!(std::ptr::eq(common[3], std::ptr::from_ref(&left[6])));
        assert_eq!(
            intersect_sorted(&[1, 2, 2, 3], &[2, 3, 3]),
            Ok(vec![&2, &3])
        );
    }

    #[test]
    fn disjoint_or_empty_input_has_no_common_items() {
        let left = [1, 2, 2, 2, 3, 4, 6];
        let right = [0, 2, 2, 3, 3, 5, 6, 7];
        assert_eq!(intersect_sorted(&[1, 3], &[2, 4]), Ok(Vec::new()));
        assert_eq!(intersect_sorted(&left, &[]), Ok(Vec::new()));
        assert_eq!(intersect_sorted(&[], &right), Ok(Vec::new()));
        assert_eq!(intersect_sorted::<u8>(&[], &[]), Ok(Vec::new()));
    }

    #[test]
    fn rejects_unsorted_input_even_when_the_other_slice_is_empty() {
        let right = [0, 2, 2, 3, 3, 5, 6, 7];
        assert_eq!(intersect_sorted(&[3, 2], &right), Err(UnsortedInput));
        assert_eq!(intersect_sorted(&[], &[1, 0]), Err(UnsortedInput));
        assert_eq!(intersect_sorted(&[1, 0], &[]), Err(UnsortedInput));
        assert_eq!(intersect_sorted(&[1], &[1, 3, 2]), Err(UnsortedInput));
    }

    #[test]
    fn borrows_results_only_from_the_left_slice() {
        let owned = [String::from("apple"), String::from("pear")];
        let common = {
            let query = [String::from("pear")];
            intersect_sorted(&owned, &query).expect("both slices are sorted")
        };
        assert!(std::ptr::eq(common[0], std::ptr::from_ref(&owned[1])));
    }
}
