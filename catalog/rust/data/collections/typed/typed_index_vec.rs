//! Store append-only values behind typed integer indexes that distinguish unrelated index domains at compile time.

use std::{
    collections::TryReserveError,
    fmt,
    hash::{Hash, Hasher},
    marker::PhantomData,
};

/// Stable position within one explicitly chosen index domain.
pub struct TypedIndex<Tag> {
    offset: usize,
    marker: PhantomData<fn() -> Tag>,
}

impl<Tag> Copy for TypedIndex<Tag> {}
impl<Tag> Clone for TypedIndex<Tag> {
    fn clone(&self) -> Self {
        *self
    }
}
impl<Tag> fmt::Debug for TypedIndex<Tag> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_tuple("TypedIndex")
            .field(&self.offset)
            .finish()
    }
}
impl<Tag> PartialEq for TypedIndex<Tag> {
    fn eq(&self, other: &Self) -> bool {
        self.offset == other.offset
    }
}
impl<Tag> Eq for TypedIndex<Tag> {}
impl<Tag> PartialOrd for TypedIndex<Tag> {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}
impl<Tag> Ord for TypedIndex<Tag> {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.offset.cmp(&other.offset)
    }
}
impl<Tag> Hash for TypedIndex<Tag> {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.offset.hash(state);
    }
}

impl<Tag> TypedIndex<Tag> {
    /// Explicitly convert the typed index to its numeric representation.
    #[must_use]
    pub const fn offset(self) -> usize {
        self.offset
    }
}

/// Failed append preserving the value that could not be stored.
#[derive(Debug)]
pub struct InsertError<T> {
    /// Original value.
    pub value: T,
    /// Allocation failure.
    pub cause: TryReserveError,
}

/// Append-only collection addressed by typed indexes.
pub struct TypedIndexVec<Tag, T> {
    values: Vec<T>,
    marker: PhantomData<fn() -> Tag>,
}

impl<Tag, T> Default for TypedIndexVec<Tag, T> {
    fn default() -> Self {
        Self {
            values: Vec::new(),
            marker: PhantomData,
        }
    }
}

impl<Tag, T> TypedIndexVec<Tag, T> {
    /// Append a value and return its stable typed index.
    ///
    /// # Errors
    /// Returns the original owned value and reservation failure if storage cannot grow.
    pub fn try_insert(&mut self, value: T) -> Result<TypedIndex<Tag>, InsertError<T>> {
        if let Err(cause) = self.values.try_reserve(1) {
            return Err(InsertError { value, cause });
        }
        let index = TypedIndex {
            offset: self.values.len(),
            marker: PhantomData,
        };
        self.values.push(value);
        Ok(index)
    }

    /// Borrow a value selected by a typed index, if present.
    #[must_use]
    pub fn get(&self, index: TypedIndex<Tag>) -> Option<&T> {
        self.values.get(index.offset)
    }

    /// Mutably borrow the value while preserving its stable index.
    pub fn get_mut(&mut self, index: TypedIndex<Tag>) -> Option<&mut T> {
        self.values.get_mut(index.offset)
    }

    /// Iterate typed positions paired with their borrowed values.
    pub fn iter(&self) -> impl Iterator<Item = (TypedIndex<Tag>, &T)> {
        self.values.iter().enumerate().map(|(offset, value)| {
            (
                TypedIndex {
                    offset,
                    marker: PhantomData,
                },
                value,
            )
        })
    }

    /// Return current value count.
    #[must_use]
    pub fn len(&self) -> usize {
        self.values.len()
    }

    /// Return whether no values have been inserted.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.values.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn indexes_stay_stable_across_growth_and_mutation() {
        struct Task;
        let mut tasks = TypedIndexVec::<Task, _>::default();
        let first = tasks.try_insert(String::from("one")).expect("small");
        let second = tasks.try_insert(String::from("two")).expect("small");
        tasks.get_mut(first).expect("exists").push('!');
        assert_eq!(tasks.get(first).map(String::as_str), Some("one!"));
        assert_eq!(tasks.get(second).map(String::as_str), Some("two"));
        assert_eq!(
            tasks
                .iter()
                .map(|(index, _)| index.offset())
                .collect::<Vec<_>>(),
            [0, 1]
        );
    }

    #[test]
    fn marker_type_needs_no_copy_or_ordering_implementation() {
        struct Task;
        let mut values = TypedIndexVec::<Task, _>::default();
        let index = values.try_insert(7).expect("small");
        let copy = index;
        assert_eq!(index, copy);
        assert_eq!(values.get(copy), Some(&7));
        assert_eq!(values.len(), 1);
    }
}
