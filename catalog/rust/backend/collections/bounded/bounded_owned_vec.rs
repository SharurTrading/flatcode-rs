//! Maintain an owned vector with a fixed logical item limit and recoverable batch admission.

/// Rejected single or batch admission preserving its original payload.
#[derive(Debug, PartialEq, Eq)]
pub enum AdmissionError<T> {
    /// Admission would exceed the logical item limit.
    Full(T),
    /// Storage reservation failed.
    Capacity(T),
}

/// Vector whose element count cannot exceed a configured limit.
pub struct BoundedOwnedVec<T> {
    limit: usize,
    values: Vec<T>,
}

impl<T> BoundedOwnedVec<T> {
    /// Construct an empty bounded vector without allocating its full limit.
    #[must_use]
    pub const fn new(limit: usize) -> Self {
        Self {
            limit,
            values: Vec::new(),
        }
    }

    /// Try to append one item, preserving its ownership on rejection.
    ///
    /// # Errors
    /// Returns the original item if the logical limit or allocation is exceeded.
    pub fn try_push(&mut self, value: T) -> Result<(), AdmissionError<T>> {
        if self.values.len() >= self.limit {
            return Err(AdmissionError::Full(value));
        }
        if self.values.try_reserve(1).is_err() {
            return Err(AdmissionError::Capacity(value));
        }
        self.values.push(value);
        Ok(())
    }

    /// Append an entire vector atomically with respect to the logical item limit.
    ///
    /// # Errors
    /// Returns the original vector on capacity or limit failure.
    pub fn try_extend(&mut self, mut values: Vec<T>) -> Result<(), AdmissionError<Vec<T>>> {
        if values.len() > self.limit.saturating_sub(self.values.len()) {
            return Err(AdmissionError::Full(values));
        }
        if self.values.try_reserve(values.len()).is_err() {
            return Err(AdmissionError::Capacity(values));
        }
        self.values.append(&mut values);
        Ok(())
    }

    /// Borrow current items.
    #[must_use]
    pub fn as_slice(&self) -> &[T] {
        &self.values
    }

    /// Mutably borrow items while preserving their count.
    pub fn as_mut_slice(&mut self) -> &mut [T] {
        &mut self.values
    }

    /// Remove the last item, if present.
    pub fn pop(&mut self) -> Option<T> {
        self.values.pop()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn batch_rejection_preserves_input_and_existing_values() {
        let mut values = BoundedOwnedVec::new(2);
        assert_eq!(values.try_push(String::from("a")), Ok(()));
        assert_eq!(
            values.try_extend(vec![String::from("b"), String::from("c")]),
            Err(AdmissionError::Full(vec![
                String::from("b"),
                String::from("c")
            ]))
        );
        assert_eq!(values.as_slice(), &[String::from("a")]);
    }

    #[test]
    fn counts_zero_sized_items_and_reuses_released_capacity() {
        let mut values = BoundedOwnedVec::new(1);
        assert_eq!(values.try_push(()), Ok(()));
        assert_eq!(values.try_push(()), Err(AdmissionError::Full(())));
        assert_eq!(values.pop(), Some(()));
        assert_eq!(values.try_extend(vec![()]), Ok(()));
    }
}
