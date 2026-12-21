//! Move owned records into a checked batch only after every caller-supplied validation succeeds.

/// Failure checking the original owned record batch.
#[derive(Debug, PartialEq, Eq)]
pub enum BatchCheckError<T, E> {
    /// Item count exceeds caller budget.
    Budget(Vec<T>),
    /// A record failed the supplied validation.
    Invalid {
        /// Original record position.
        index: usize,
        /// All original owned records.
        values: Vec<T>,
        /// Validation error.
        cause: E,
    },
}

/// Application failure retaining the previously checked batch.
#[derive(Debug)]
pub struct BatchApplyError<T, E> {
    /// Checked batch available for caller-controlled recovery.
    pub batch: CheckedBatch<T>,
    /// Application failure.
    pub cause: E,
}

/// Owned records that passed the supplied local validation callback.
#[derive(Debug)]
pub struct CheckedBatch<T> {
    values: Vec<T>,
}

impl<T> CheckedBatch<T> {
    /// Validate every record without changing ownership or order.
    ///
    /// # Errors
    /// Reports item budget or first validation failure, retaining original values.
    pub fn check<E>(
        values: Vec<T>,
        max_items: usize,
        mut validate: impl FnMut(&T) -> Result<(), E>,
    ) -> Result<Self, BatchCheckError<T, E>> {
        if values.len() > max_items {
            return Err(BatchCheckError::Budget(values));
        }
        for (index, value) in values.iter().enumerate() {
            if let Err(cause) = validate(value) {
                return Err(BatchCheckError::Invalid {
                    index,
                    values,
                    cause,
                });
            }
        }
        Ok(Self { values })
    }

    /// Borrow the locally checked records without exposing mutable access.
    #[must_use]
    pub fn as_slice(&self) -> &[T] {
        &self.values
    }

    /// Apply an operation to checked records and consume them only on success.
    ///
    /// # Errors
    /// Returns the original checked batch together with operation error.
    pub fn apply<R, E>(
        self,
        operation: impl FnOnce(&[T]) -> Result<R, E>,
    ) -> Result<R, BatchApplyError<T, E>> {
        match operation(&self.values) {
            Ok(result) => Ok(result),
            Err(cause) => Err(BatchApplyError { batch: self, cause }),
        }
    }

    /// Consume checked state and return the owned record collection.
    #[must_use]
    pub fn into_values(self) -> Vec<T> {
        self.values
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_invalid_record_and_returns_original_batch() {
        let mut calls = Vec::new();
        let result = CheckedBatch::check(vec![1, 0, 3], 3, |value| {
            calls.push(*value);
            if *value > 0 { Ok(()) } else { Err("zero") }
        });
        assert!(
            matches!(result,Err(BatchCheckError::Invalid {index:1,values,cause:"zero"}) if values==[1,0,3])
        );
        assert_eq!(calls, [1, 0]);
    }

    #[test]
    fn failed_application_preserves_checked_owned_records() {
        let batch = CheckedBatch::check(vec![String::from("a"), String::from("b")], 2, |value| {
            if value.is_empty() {
                Err("empty")
            } else {
                Ok(())
            }
        })
        .expect("checked");
        let failure = batch
            .apply(|_| Err::<(), _>("busy"))
            .expect_err("temporary");
        assert_eq!(failure.cause, "busy");
        assert_eq!(failure.batch.as_slice(), ["a", "b"]);
        assert_eq!(
            failure
                .batch
                .apply(|records| Ok::<_, ()>(records.len()))
                .expect("applied"),
            2
        );
    }

    #[test]
    fn rejects_budget_before_authored_validation() {
        let result = CheckedBatch::check(vec![1, 2], 1, |_| -> Result<(), ()> {
            panic!("budget must precede validation")
        });
        assert!(matches!(result,Err(BatchCheckError::Budget(values)) if values==[1,2]));
    }
}
