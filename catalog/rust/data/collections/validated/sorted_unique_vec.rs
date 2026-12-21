//! Maintain an owned sorted collection with distinct values across construction and insertion.

use std::cmp::Ordering;

/// Why an owned vector did not satisfy the sorted-unique invariant.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OrderViolation {
    /// Adjacent values are descending.
    Descending,
    /// Adjacent values compare equal.
    Duplicate,
}

/// Rejected original input and first invalid adjacent pair.
#[derive(Debug)]
pub struct InvalidSortedVector<T> {
    /// Index of the second value in the invalid pair.
    pub index: usize,
    /// Kind of ordering violation.
    pub reason: OrderViolation,
    values: Vec<T>,
}

impl<T> InvalidSortedVector<T> {
    /// Recover the original input, unchanged.
    #[must_use]
    pub fn into_vec(self) -> Vec<T> {
        self.values
    }
}

/// Insertion refusal retaining the submitted value.
#[derive(Debug, PartialEq, Eq)]
pub enum SortedInsertError<T> {
    /// Equivalent value is already present.
    Duplicate(T),
    /// New item allocation failed.
    Capacity(T),
}

/// Sorted collection whose values are unique under their ordering.
///
/// Values must retain stable lawful ordering, including through interior mutability.
#[derive(Debug, PartialEq, Eq)]
pub struct SortedUniqueVec<T> {
    values: Vec<T>,
}

impl<T> Default for SortedUniqueVec<T> {
    fn default() -> Self {
        Self { values: Vec::new() }
    }
}

impl<T: Ord> TryFrom<Vec<T>> for SortedUniqueVec<T> {
    type Error = InvalidSortedVector<T>;

    fn try_from(values: Vec<T>) -> Result<Self, Self::Error> {
        for (index, pair) in values.windows(2).enumerate() {
            let reason = match pair[0].cmp(&pair[1]) {
                Ordering::Less => continue,
                Ordering::Equal => OrderViolation::Duplicate,
                Ordering::Greater => OrderViolation::Descending,
            };
            return Err(InvalidSortedVector {
                index: index.saturating_add(1),
                reason,
                values,
            });
        }
        Ok(Self { values })
    }
}

impl<T> AsRef<[T]> for SortedUniqueVec<T> {
    fn as_ref(&self) -> &[T] {
        &self.values
    }
}
impl<T> IntoIterator for SortedUniqueVec<T> {
    type Item = T;
    type IntoIter = std::vec::IntoIter<T>;
    fn into_iter(self) -> Self::IntoIter {
        self.values.into_iter()
    }
}
impl<'a, T> IntoIterator for &'a SortedUniqueVec<T> {
    type Item = &'a T;
    type IntoIter = std::slice::Iter<'a, T>;
    fn into_iter(self) -> Self::IntoIter {
        self.values.iter()
    }
}

impl<T: Ord> SortedUniqueVec<T> {
    /// Borrow the whole collection in ascending order.
    #[must_use]
    pub fn as_slice(&self) -> &[T] {
        &self.values
    }

    /// Iterate through values in ascending order.
    pub fn iter(&self) -> std::slice::Iter<'_, T> {
        self.values.iter()
    }

    /// Borrow an equivalent stored value.
    #[must_use]
    pub fn get(&self, value: &T) -> Option<&T> {
        self.values
            .binary_search(value)
            .ok()
            .and_then(|index| self.values.get(index))
    }

    /// Insert a distinct value at its sorted location.
    ///
    /// # Errors
    /// Returns the original value on duplicate or failed allocation.
    pub fn try_insert(&mut self, value: T) -> Result<(), SortedInsertError<T>> {
        let Err(index) = self.values.binary_search(&value) else {
            return Err(SortedInsertError::Duplicate(value));
        };
        if self.values.try_reserve(1).is_err() {
            return Err(SortedInsertError::Capacity(value));
        }
        self.values.insert(index, value);
        Ok(())
    }

    /// Remove and return an equivalent stored value if present.
    pub fn remove(&mut self, value: &T) -> Option<T> {
        let index = self.values.binary_search(value).ok()?;
        Some(self.values.remove(index))
    }

    /// Consume the collection and return its sorted vector.
    #[must_use]
    pub fn into_vec(self) -> Vec<T> {
        self.values
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn distinguishes_descending_input_and_duplicates() {
        let error = SortedUniqueVec::try_from(vec![1, 3, 2, 4]).expect_err("descending pair");
        assert_eq!((error.index, error.reason), (2, OrderViolation::Descending));
        assert_eq!(error.into_vec(), [1, 3, 2, 4]);
        let error = SortedUniqueVec::try_from(vec![1, 1, 2]).expect_err("duplicate");
        assert_eq!((error.index, error.reason), (1, OrderViolation::Duplicate));
    }

    #[test]
    fn maintains_order_and_returns_duplicate_value() {
        let mut values =
            SortedUniqueVec::try_from(vec![String::from("a"), String::from("c")]).expect("valid");
        assert_eq!(values.try_insert(String::from("b")), Ok(()));
        assert_eq!(
            values.try_insert(String::from("a")),
            Err(SortedInsertError::Duplicate(String::from("a")))
        );
        assert_eq!(
            values.get(&String::from("b")).map(String::as_str),
            Some("b")
        );
        assert_eq!(values.remove(&String::from("b")).as_deref(), Some("b"));
        assert_eq!(values.into_vec(), [String::from("a"), String::from("c")]);
    }
}
