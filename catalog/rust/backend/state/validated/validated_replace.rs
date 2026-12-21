//! Own one validated value and replace it only after a candidate passes its retained validation rule.

/// Owned candidate rejected by validation.
#[derive(Debug, PartialEq, Eq)]
pub struct Rejected<T, E> {
    /// Candidate returned to the caller.
    pub candidate: T,
    /// Validation failure.
    pub error: E,
}

/// Initialization failure retaining both initial value and validator.
pub struct RejectedInitial<T, V, E> {
    /// Rejected candidate value.
    pub candidate: T,
    /// Original validation rule.
    pub validator: V,
    /// Validation error.
    pub error: E,
}

impl<T: std::fmt::Debug, V, E: std::fmt::Debug> std::fmt::Debug for RejectedInitial<T, V, E> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("RejectedInitial")
            .field("candidate", &self.candidate)
            .field("error", &self.error)
            .finish_non_exhaustive()
    }
}

/// Failure creating or validating an update candidate.
#[derive(Debug, PartialEq, Eq)]
pub enum UpdateError<T, E, U> {
    /// Candidate creation failed before validation.
    Operation(U),
    /// Candidate was produced but rejected by validation.
    Validation(Rejected<T, E>),
}

/// One authoritative value protected by a retained validation rule.
///
/// Callers must keep the validation rule stable and respect logical immutability of borrowed values,
/// including through interior mutability. Callbacks own their separate effects.
pub struct ValidatedReplace<T, V> {
    value: T,
    validator: V,
}

impl<T, V, E> ValidatedReplace<T, V>
where
    V: Fn(&T) -> Result<(), E>,
{
    /// Validate the initial value and retain the validator.
    ///
    /// # Errors
    /// Returns the initial value unchanged along with validation failure.
    pub fn new(initial: T, validator: V) -> Result<Self, RejectedInitial<T, V, E>> {
        match validator(&initial) {
            Ok(()) => Ok(Self {
                value: initial,
                validator,
            }),
            Err(error) => Err(RejectedInitial {
                candidate: initial,
                validator,
                error,
            }),
        }
    }

    /// Borrow the live validated value.
    #[must_use]
    pub const fn get(&self) -> &T {
        &self.value
    }

    /// Validate and replace the live value, returning its previous owner.
    ///
    /// # Errors
    /// Returns the rejected candidate without changing the live value.
    pub fn replace(&mut self, candidate: T) -> Result<T, Rejected<T, E>> {
        if let Err(error) = (self.validator)(&candidate) {
            return Err(Rejected { candidate, error });
        }
        Ok(std::mem::replace(&mut self.value, candidate))
    }

    /// Create a replacement from borrowed live state, then validate and commit it.
    ///
    /// # Errors
    /// Reports candidate creation and validation failures separately, preserving live state on either.
    pub fn try_update<U>(
        &mut self,
        operation: impl FnOnce(&T) -> Result<T, U>,
    ) -> Result<(), UpdateError<T, E, U>> {
        let candidate = operation(&self.value).map_err(UpdateError::Operation)?;
        self.replace(candidate).map_err(UpdateError::Validation)?;
        Ok(())
    }

    /// Consume the validated cell and return its owned value.
    #[must_use]
    pub fn into_inner(self) -> T {
        self.value
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn failed_initialization_returns_owned_candidate() {
        let result = ValidatedReplace::new(String::new(), |value| {
            if value.is_empty() {
                Err("empty")
            } else {
                Ok(())
            }
        });
        let failure = result.err().expect("invalid candidate");
        assert_eq!(failure.candidate, String::new());
        assert_eq!(failure.error, "empty");
        assert_eq!((failure.validator)(&String::from("valid")), Ok(()));
    }

    #[test]
    fn failed_candidate_validation_preserves_live_state() {
        let mut cell = ValidatedReplace::new(4, |value| {
            if *value > 0 {
                Ok(())
            } else {
                Err("nonpositive")
            }
        })
        .expect("valid");
        assert_eq!(
            cell.replace(0),
            Err(Rejected {
                candidate: 0,
                error: "nonpositive"
            })
        );
        assert_eq!(cell.get(), &4);
        assert_eq!(cell.replace(8), Ok(4));
        assert_eq!(cell.get(), &8);
    }

    #[test]
    fn distinguishes_creator_error_from_validation_error() {
        let mut cell = ValidatedReplace::new(4, |value| {
            if *value > 0 {
                Ok(())
            } else {
                Err("nonpositive")
            }
        })
        .expect("valid");
        assert_eq!(
            cell.try_update(|_| Err::<i32, _>("unavailable")),
            Err(UpdateError::Operation("unavailable"))
        );
        assert_eq!(
            cell.try_update(|_| Ok::<_, ()>(-1)),
            Err(UpdateError::Validation(Rejected {
                candidate: -1,
                error: "nonpositive"
            }))
        );
        assert_eq!(cell.get(), &4);
        assert_eq!(cell.try_update(|value| Ok::<_, ()>(*value + 2)), Ok(()));
        assert_eq!(cell.into_inner(), 6);
    }
}
