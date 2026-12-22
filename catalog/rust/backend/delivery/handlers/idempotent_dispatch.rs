//! Handler dispatch guarded by idempotency key claims.

use std::fmt;

use crate::idempotency::{ClaimDecision, IdempotencyError, IdempotencyKeys};

/// Outcome of a dispatch that did not fail.
#[derive(Debug, PartialEq, Eq)]
pub enum DispatchOutcome<R> {
    /// The handler ran for the first time under this key.
    Executed(R),
    /// The key was already claimed; the handler did not run.
    Duplicate,
}

/// Why a dispatch could not complete.
#[derive(Debug, PartialEq, Eq)]
pub enum DispatchError<E> {
    /// The idempotency key could not be claimed; handler did not run.
    Claim(IdempotencyError),
    /// The handler failed; its key claim was forgotten for retry.
    Handler(E),
}

impl<E: fmt::Display> fmt::Display for DispatchError<E> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Claim(error) => write!(formatter, "idempotency claim failed: {error}"),
            Self::Handler(error) => write!(formatter, "handler failed: {error}"),
        }
    }
}

impl<E: std::error::Error> std::error::Error for DispatchError<E> {}

/// Runs a handler at most once per idempotency key while claimed.
///
/// A successful handler keeps its claim, so duplicate dispatches are
/// reported without running the handler again. A failed handler
/// forgets its claim, so the same key may be retried.
pub struct IdempotentDispatch {
    keys: IdempotencyKeys,
}

impl IdempotentDispatch {
    /// Creates a dispatcher bounded by key count and key byte length.
    ///
    /// # Errors
    /// Returns an error if either configured bound is zero.
    pub fn new(capacity: usize, max_key_bytes: usize) -> Result<Self, IdempotencyError> {
        Ok(Self {
            keys: IdempotencyKeys::new(capacity, max_key_bytes)?,
        })
    }

    /// Claims `key` and runs `handler` on first claim only.
    ///
    /// # Errors
    /// Returns `DispatchError::Claim` without running the handler when
    /// the key is invalid or capacity is exhausted, and
    /// `DispatchError::Handler` when the handler fails, forgetting
    /// the claim so the dispatch can be retried.
    pub fn dispatch<R, E>(
        &mut self,
        key: &str,
        handler: impl FnOnce() -> Result<R, E>,
    ) -> Result<DispatchOutcome<R>, DispatchError<E>> {
        match self.keys.claim(key).map_err(DispatchError::Claim)? {
            ClaimDecision::AlreadyClaimed => Ok(DispatchOutcome::Duplicate),
            ClaimDecision::Claimed => match handler() {
                Ok(result) => Ok(DispatchOutcome::Executed(result)),
                Err(error) => {
                    self.keys.forget(key);
                    Err(DispatchError::Handler(error))
                }
            },
        }
    }

    /// Returns how many keys are currently claimed.
    #[must_use]
    pub fn claimed_count(&self) -> usize {
        self.keys.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    #[test]
    fn invalid_configuration_is_rejected() {
        assert!(matches!(
            IdempotentDispatch::new(0, 8),
            Err(IdempotencyError::ZeroCapacity)
        ));
        assert!(matches!(
            IdempotentDispatch::new(8, 0),
            Err(IdempotencyError::ZeroKeyLengthLimit)
        ));
    }

    #[test]
    fn first_dispatch_executes_and_keeps_the_claim() {
        let mut dispatcher = IdempotentDispatch::new(4, 16).expect("valid configuration");
        let outcome = dispatcher.dispatch("order-1", || Ok::<_, &str>(42));
        assert_eq!(outcome, Ok(DispatchOutcome::Executed(42)));
        assert_eq!(dispatcher.claimed_count(), 1);
    }

    #[test]
    fn duplicate_dispatch_does_not_run_the_handler() {
        let mut dispatcher = IdempotentDispatch::new(4, 16).expect("valid configuration");
        assert_eq!(
            dispatcher.dispatch("order-1", || Ok::<_, &str>("done")),
            Ok(DispatchOutcome::Executed("done"))
        );
        let ran = Cell::new(false);
        let outcome = dispatcher.dispatch("order-1", || {
            ran.set(true);
            Ok::<_, &str>("again")
        });
        assert_eq!(outcome, Ok(DispatchOutcome::Duplicate));
        assert!(!ran.get());
        assert_eq!(dispatcher.claimed_count(), 1);
    }

    #[test]
    fn claim_failure_does_not_run_the_handler() {
        let mut dispatcher = IdempotentDispatch::new(1, 4).expect("valid configuration");
        let ran = Cell::new(false);
        let outcome = dispatcher.dispatch("key-too-long", || {
            ran.set(true);
            Ok::<_, &str>(())
        });
        assert_eq!(
            outcome,
            Err(DispatchError::Claim(IdempotencyError::KeyTooLong))
        );
        assert!(!ran.get());
        assert_eq!(dispatcher.claimed_count(), 0);

        assert_eq!(
            dispatcher.dispatch("k1", || Ok::<_, &str>(())),
            Ok(DispatchOutcome::Executed(()))
        );
        let outcome = dispatcher.dispatch("k2", || {
            ran.set(true);
            Ok::<_, &str>(())
        });
        assert_eq!(
            outcome,
            Err(DispatchError::Claim(IdempotencyError::CapacityExhausted))
        );
        assert!(!ran.get());
        assert_eq!(dispatcher.claimed_count(), 1);
    }

    #[test]
    fn handler_failure_forgets_the_key_so_retry_executes() {
        let mut dispatcher = IdempotentDispatch::new(4, 16).expect("valid configuration");
        let failed = dispatcher.dispatch("order-9", || Err::<(), _>("warehouse down"));
        assert_eq!(failed, Err(DispatchError::Handler("warehouse down")));
        assert_eq!(dispatcher.claimed_count(), 0);
        let retried = dispatcher.dispatch("order-9", || Ok::<_, &str>("shipped"));
        assert_eq!(retried, Ok(DispatchOutcome::Executed("shipped")));
        assert_eq!(dispatcher.claimed_count(), 1);
    }

    #[test]
    fn distinct_keys_execute_independently() {
        let mut dispatcher = IdempotentDispatch::new(4, 16).expect("valid configuration");
        assert_eq!(
            dispatcher.dispatch("a", || Ok::<_, &str>(1)),
            Ok(DispatchOutcome::Executed(1))
        );
        assert_eq!(
            dispatcher.dispatch("b", || Ok::<_, &str>(2)),
            Ok(DispatchOutcome::Executed(2))
        );
        assert_eq!(
            dispatcher.dispatch("a", || Ok::<_, &str>(3)),
            Ok(DispatchOutcome::Duplicate)
        );
        assert_eq!(dispatcher.claimed_count(), 2);
    }
}
