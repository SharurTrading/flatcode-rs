//! Advance a uniquely owned pending payload into a completed result while allowing a failed operation to return its payload for retry.

/// Error from applying a pending transition.
#[derive(Debug, PartialEq, Eq)]
pub enum TransitionError<E> {
    /// No pending operation remains.
    Complete,
    /// Operation rejected the payload and returned it for retry.
    Rejected(E),
}

enum State<T, R> {
    Pending(T),
    Complete(R),
}

/// Owned work that is pending or successfully completed.
pub struct RecoverableTransition<T, R> {
    state: State<T, R>,
}

impl<T, R> RecoverableTransition<T, R> {
    /// Create a pending transition with its initial payload.
    #[must_use]
    pub const fn pending(input: T) -> Self {
        Self {
            state: State::Pending(input),
        }
    }

    /// Borrow the pending payload, if present.
    #[must_use]
    pub const fn input(&self) -> Option<&T> {
        match &self.state {
            State::Pending(value) => Some(value),
            State::Complete(_) => None,
        }
    }

    /// Borrow the completed result, if present.
    #[must_use]
    pub const fn result(&self) -> Option<&R> {
        match &self.state {
            State::Pending(_) => None,
            State::Complete(value) => Some(value),
        }
    }

    /// Consume the state and apply the pending operation, returning the next authoritative state.
    ///
    /// # Errors
    /// Reports a completed transition or an operation rejection. The returned state retains the original payload on rejection.
    pub fn apply<E>(
        self,
        operation: impl FnOnce(T) -> Result<R, (T, E)>,
    ) -> (Self, Result<(), TransitionError<E>>) {
        let (state, outcome) = match self.state {
            State::Pending(input) => match operation(input) {
                Ok(result) => (State::Complete(result), Ok(())),
                Err((input, error)) => {
                    (State::Pending(input), Err(TransitionError::Rejected(error)))
                }
            },
            State::Complete(result) => (State::Complete(result), Err(TransitionError::Complete)),
        };
        (Self { state }, outcome)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn failed_operation_returns_pending_payload_for_retry() {
        let pending = RecoverableTransition::<String, usize>::pending(String::from("draft"));
        let (pending, result) = pending.apply(|value| Err((value, "temporary")));
        assert_eq!(result, Err(TransitionError::Rejected("temporary")));
        assert_eq!(pending.input().map(String::as_str), Some("draft"));
        let (complete, result) = pending.apply(|value| Ok::<_, (String, ())>(value.len()));
        assert_eq!(result, Ok(()));
        assert_eq!(complete.result(), Some(&5));
    }

    #[test]
    fn completed_transition_does_not_execute_again() {
        let pending = RecoverableTransition::<i32, i32>::pending(4);
        let (complete, result) = pending.apply(|value| Ok::<_, (i32, ())>(value + 1));
        assert_eq!(result, Ok(()));
        let (complete, result) = complete.apply::<()>(|_| panic!("completed work must not run"));
        assert_eq!(result, Err(TransitionError::Complete));
        assert_eq!(complete.result(), Some(&5));
    }
}
