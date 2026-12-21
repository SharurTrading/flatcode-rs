//! Validate a borrowed sequence lazily as items are consumed, yielding only strictly increasing observations.

/// Position at which ascending order ceased to be strictly increasing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OrderingError {
    /// Position of the first invalid item.
    pub index: usize,
}

/// Lazy borrowed strict-order validator.
pub struct StrictlyIncreasingIter<'a, T> {
    values: &'a [T],
    position: usize,
    done: bool,
}

impl<'a, T> StrictlyIncreasingIter<'a, T> {
    /// Wrap a borrowed input slice without scanning it.
    #[must_use]
    pub const fn new(values: &'a [T]) -> Self {
        Self {
            values,
            position: 0,
            done: false,
        }
    }
}

impl<'a, T: Ord> Iterator for StrictlyIncreasingIter<'a, T> {
    type Item = Result<&'a T, OrderingError>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.done {
            return None;
        }
        let Some(value) = self.values.get(self.position) else {
            self.done = true;
            return None;
        };
        if self.position != 0
            && self
                .values
                .get(self.position.saturating_sub(1))
                .is_some_and(|prior| prior >= value)
        {
            self.done = true;
            return Some(Err(OrderingError {
                index: self.position,
            }));
        }
        self.position = self.position.saturating_add(1);
        Some(Ok(value))
    }
}

impl<T: Ord> std::iter::FusedIterator for StrictlyIncreasingIter<'_, T> {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn yields_valid_prefix_then_reports_first_invalid_position() {
        let values = [1, 3, 3, 0, 5];
        let mut input = StrictlyIncreasingIter::new(&values);
        assert_eq!(input.next(), Some(Ok(&values[0])));
        assert_eq!(input.next(), Some(Ok(&values[1])));
        assert_eq!(input.next(), Some(Err(OrderingError { index: 2 })));
        assert_eq!(input.next(), None);
    }

    #[test]
    fn retains_borrowed_references_and_valid_absence() {
        let values = [1, 2, 3];
        let output = StrictlyIncreasingIter::new(&values)
            .collect::<Result<Vec<_>, _>>()
            .expect("valid");
        assert!(std::ptr::eq(output[1], std::ptr::from_ref(&values[1])));
        assert_eq!(StrictlyIncreasingIter::<i32>::new(&[]).next(), None);
    }
}
