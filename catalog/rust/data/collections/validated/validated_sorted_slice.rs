//! Borrow an ascending slice after validating its order once, then reuse the invariant for binary queries.

use std::ops::Range;

/// Index of the second element in the first descending pair.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UnsortedAt(pub usize);

/// Borrowed ascending view.
///
/// Ordering-relevant state must remain unchanged for the lifetime of the view.
#[derive(Debug)]
pub struct ValidatedSortedSlice<'a, T> {
    values: &'a [T],
}

impl<'a, T: Ord> ValidatedSortedSlice<'a, T> {
    /// Validate ascending order and retain the borrowed data.
    ///
    /// # Errors
    /// Reports the first index violating ascending order.
    pub fn new(values: &'a [T]) -> Result<Self, UnsortedAt> {
        if let Some(index) = values.windows(2).position(|pair| pair[0] > pair[1]) {
            return Err(UnsortedAt(index.saturating_add(1)));
        }
        Ok(Self { values })
    }

    /// Find the first position not below the requested value.
    #[must_use]
    pub fn lower_bound(&self, value: &T) -> usize {
        self.values.partition_point(|item| item < value)
    }

    /// Find the first position strictly above the requested value.
    #[must_use]
    pub fn upper_bound(&self, value: &T) -> usize {
        self.values.partition_point(|item| item <= value)
    }

    /// Find the entire equal-value range.
    #[must_use]
    pub fn equal_range(&self, value: &T) -> Range<usize> {
        self.lower_bound(value)..self.upper_bound(value)
    }

    /// Borrow the first occurrence of an equal value, if present.
    #[must_use]
    pub fn get(&self, value: &T) -> Option<&'a T> {
        let position = self.lower_bound(value);
        self.values.get(position).filter(|stored| *stored == value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn returns_first_equal_occurrence_and_full_duplicate_range() {
        let values = [1, 2, 2, 2, 4];
        let sorted = ValidatedSortedSlice::new(&values).expect("ascending");
        assert_eq!(sorted.equal_range(&2), 1..4);
        assert!(std::ptr::eq(
            sorted.get(&2).expect("exists"),
            std::ptr::from_ref(&values[1])
        ));
    }

    #[test]
    fn distinguishes_invalid_order_from_valid_absence() {
        assert_eq!(
            ValidatedSortedSlice::new(&[1, 4, 2]).err(),
            Some(UnsortedAt(2))
        );
        let sorted = ValidatedSortedSlice::new(&[1, 4, 8]).expect("ascending");
        assert_eq!(sorted.equal_range(&5), 2..2);
        assert_eq!(sorted.get(&5), None);
    }
}
