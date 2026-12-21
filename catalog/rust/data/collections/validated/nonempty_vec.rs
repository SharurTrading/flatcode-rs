//! Keep a nonempty owned collection nonempty across construction and mutation.

/// An empty vector rejected by the nonempty collection constructor.
#[derive(Debug)]
pub struct EmptyVector<T>(Vec<T>);

impl<T> EmptyVector<T> {
    /// Recover the original empty vector, including its allocation.
    #[must_use]
    pub fn into_vec(self) -> Vec<T> {
        self.0
    }
}

/// A vector guaranteed to contain at least one item.
#[derive(Debug, PartialEq, Eq)]
pub struct NonEmptyVec<T> {
    values: Vec<T>,
}

impl<T> TryFrom<Vec<T>> for NonEmptyVec<T> {
    type Error = EmptyVector<T>;

    fn try_from(values: Vec<T>) -> Result<Self, Self::Error> {
        if values.is_empty() {
            Err(EmptyVector(values))
        } else {
            Ok(Self { values })
        }
    }
}

impl<T> AsRef<[T]> for NonEmptyVec<T> {
    fn as_ref(&self) -> &[T] {
        self.as_slice()
    }
}
impl<T> IntoIterator for NonEmptyVec<T> {
    type Item = T;
    type IntoIter = std::vec::IntoIter<T>;
    fn into_iter(self) -> Self::IntoIter {
        self.values.into_iter()
    }
}
impl<'a, T> IntoIterator for &'a NonEmptyVec<T> {
    type Item = &'a T;
    type IntoIter = std::slice::Iter<'a, T>;
    fn into_iter(self) -> Self::IntoIter {
        self.values.iter()
    }
}

impl<T> NonEmptyVec<T> {
    /// Create a nonempty collection containing the initial item.
    #[must_use]
    pub fn new(first: T) -> Self {
        Self {
            values: vec![first],
        }
    }

    /// Borrow the first item.
    #[must_use]
    pub fn first(&self) -> &T {
        &self.values[0]
    }

    /// Borrow the last item.
    #[must_use]
    pub fn last(&self) -> &T {
        &self.values[self.values.len().saturating_sub(1)]
    }

    /// Borrow all items without exposing a way to change their count.
    #[must_use]
    pub fn as_slice(&self) -> &[T] {
        &self.values
    }

    /// Iterate through the collection without consuming owned values.
    pub fn iter(&self) -> std::slice::Iter<'_, T> {
        self.values.iter()
    }

    /// Append an item, returning it unchanged if allocation fails.
    ///
    /// # Errors
    /// Returns the original item on a failed allocation.
    pub fn try_push(&mut self, value: T) -> Result<(), T> {
        if self.values.try_reserve(1).is_err() {
            return Err(value);
        }
        self.values.push(value);
        Ok(())
    }

    /// Remove the last item only when another item remains.
    pub fn pop_tail(&mut self) -> Option<T> {
        if self.values.len() > 1 {
            self.values.pop()
        } else {
            None
        }
    }

    /// Consume the nonempty collection and return its vector.
    #[must_use]
    pub fn into_vec(self) -> Vec<T> {
        self.values
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_empty_vector_and_returns_original_allocation() {
        let empty = Vec::<String>::with_capacity(4);
        let capacity = empty.capacity();
        let rejected = NonEmptyVec::try_from(empty).expect_err("cannot be empty");
        assert_eq!(rejected.into_vec().capacity(), capacity);
    }

    #[test]
    fn protects_last_item_from_removal() {
        let mut values = NonEmptyVec::new(String::from("first"));
        assert_eq!(values.pop_tail(), None);
        assert_eq!(values.try_push(String::from("second")), Ok(()));
        assert_eq!(values.first(), "first");
        assert_eq!(values.last(), "second");
        assert_eq!(values.pop_tail().as_deref(), Some("second"));
        assert_eq!(values.pop_tail(), None);
        assert_eq!(values.as_slice(), &[String::from("first")]);
    }

    #[test]
    fn supports_standard_borrowed_and_owned_iteration() {
        let values =
            NonEmptyVec::try_from(vec![String::from("a"), String::from("b")]).expect("nonempty");
        assert_eq!(
            (&values)
                .into_iter()
                .map(String::as_str)
                .collect::<Vec<_>>(),
            ["a", "b"]
        );
        assert_eq!(
            values.into_iter().collect::<Vec<_>>(),
            [String::from("a"), String::from("b")]
        );
    }
}
