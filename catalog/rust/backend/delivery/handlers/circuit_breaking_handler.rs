//! Run a handler through a circuit breaker and classify the outcome.

use crate::circuit_breaker::{CircuitBreaker, CircuitConfigError, CircuitError};

/// Outcome of offering one handler call to a [`CircuitBreakingHandler`].
#[derive(Debug, PartialEq, Eq)]
pub enum CircuitOutcome<R, E> {
    /// The breaker admitted the call and the handler succeeded.
    Handled(R),
    /// The breaker is open; the handler was not run.
    RejectedOpen {
        /// Ticks until another call can probe recovery.
        retry_after_ticks: u64,
    },
    /// The supplied time precedes the last observed time; nothing ran.
    ClockMovedBackward,
    /// The breaker admitted the call and the handler failed.
    Failed(E),
}

/// A handler gate backed by a sequential circuit breaker.
///
/// Every `Err` the handler returns counts as a failure toward opening the
/// circuit. Callers whose errors can be benign (such as a client error that
/// says nothing about downstream health) should map those to success before
/// wrapping, or they will trip the breaker. The caller supplies
/// nondecreasing ticks from one clock.
#[derive(Debug)]
pub struct CircuitBreakingHandler {
    breaker: CircuitBreaker,
}

impl CircuitBreakingHandler {
    /// Creates a closed gate opening after consecutive failures.
    ///
    /// # Errors
    /// Returns the breaker's configuration error if the failure threshold
    /// or cooldown is zero.
    pub fn new(failure_threshold: u32, cooldown_ticks: u64) -> Result<Self, CircuitConfigError> {
        Ok(Self {
            breaker: CircuitBreaker::new(failure_threshold, cooldown_ticks)?,
        })
    }

    /// Runs `handler` if the breaker admits a call at `now_tick`.
    ///
    /// Admission, execution and outcome recording all go through
    /// [`CircuitBreaker::call`]: a success closes the circuit, a failure
    /// counts toward the threshold, and the first call after the cooldown
    /// acts as the recovery probe.
    ///
    /// # Panics
    /// Propagates any panic from `handler`; the breaker does not classify
    /// panics as failures. The one-shot adaptation inside cannot panic
    /// because [`CircuitBreaker::call`] invokes its operation at most once.
    pub fn handle<R, E>(
        &mut self,
        now_tick: u64,
        handler: impl FnOnce() -> Result<R, E>,
    ) -> CircuitOutcome<R, E> {
        let mut handler = Some(handler);
        let result = self.breaker.call(now_tick, &mut || {
            // `CircuitBreaker::call` invokes its operation at most once.
            handler
                .take()
                .expect("circuit breaker invokes the handler at most once")()
        });
        match result {
            Ok(value) => CircuitOutcome::Handled(value),
            Err(CircuitError::Open { retry_after_ticks }) => {
                CircuitOutcome::RejectedOpen { retry_after_ticks }
            }
            Err(CircuitError::ClockMovedBackward) => CircuitOutcome::ClockMovedBackward,
            Err(CircuitError::Operation(error)) => CircuitOutcome::Failed(error),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    #[test]
    fn successful_handler_is_handled() {
        let mut gate = CircuitBreakingHandler::new(2, 10).expect("valid configuration");
        assert_eq!(
            gate.handle(0, || Ok::<_, &str>(7)),
            CircuitOutcome::Handled(7)
        );
    }

    #[test]
    fn handler_failure_is_failed_and_counts_toward_threshold() {
        let mut gate = CircuitBreakingHandler::new(2, 10).expect("valid configuration");
        assert_eq!(
            gate.handle(0, || Err::<(), _>("down")),
            CircuitOutcome::Failed("down")
        );
        assert_eq!(
            gate.handle(1, || Ok::<_, &str>(())),
            CircuitOutcome::Handled(())
        );
        assert_eq!(
            gate.handle(2, || Err::<(), _>("down")),
            CircuitOutcome::Failed("down")
        );
        assert_eq!(
            gate.handle(3, || Err::<(), _>("down")),
            CircuitOutcome::Failed("down")
        );
        assert_eq!(
            gate.handle(4, || Ok::<_, &str>(())),
            CircuitOutcome::RejectedOpen {
                retry_after_ticks: 9
            }
        );
    }

    #[test]
    fn open_circuit_rejects_without_running_handler() {
        let calls = Cell::new(0u32);
        let mut gate = CircuitBreakingHandler::new(1, 10).expect("valid configuration");
        assert_eq!(
            gate.handle(0, || Err::<(), _>("down")),
            CircuitOutcome::Failed("down")
        );
        let outcome = gate.handle(5, || {
            calls.set(calls.get().saturating_add(1));
            Ok::<_, &str>(())
        });
        assert_eq!(
            outcome,
            CircuitOutcome::RejectedOpen {
                retry_after_ticks: 5
            }
        );
        assert_eq!(calls.get(), 0);
    }

    #[test]
    fn successful_probe_after_cooldown_closes_circuit() {
        let mut gate = CircuitBreakingHandler::new(1, 10).expect("valid configuration");
        assert_eq!(
            gate.handle(0, || Err::<(), _>("down")),
            CircuitOutcome::Failed("down")
        );
        assert_eq!(
            gate.handle(10, || Ok::<_, &str>("back")),
            CircuitOutcome::Handled("back")
        );
        assert_eq!(
            gate.handle(11, || Ok::<_, &str>("steady")),
            CircuitOutcome::Handled("steady")
        );
    }

    #[test]
    fn failed_probe_reopens_for_a_fresh_cooldown() {
        let mut gate = CircuitBreakingHandler::new(1, 10).expect("valid configuration");
        assert_eq!(
            gate.handle(0, || Err::<(), _>("down")),
            CircuitOutcome::Failed("down")
        );
        assert_eq!(
            gate.handle(10, || Err::<(), _>("still down")),
            CircuitOutcome::Failed("still down")
        );
        assert_eq!(
            gate.handle(19, || Ok::<_, &str>(())),
            CircuitOutcome::RejectedOpen {
                retry_after_ticks: 1
            }
        );
    }

    #[test]
    fn backward_clock_is_reported_and_handler_is_not_run() {
        let calls = Cell::new(0u32);
        let mut gate = CircuitBreakingHandler::new(1, 10).expect("valid configuration");
        assert_eq!(
            gate.handle(10, || Ok::<_, &str>(())),
            CircuitOutcome::Handled(())
        );
        let outcome = gate.handle(9, || {
            calls.set(calls.get().saturating_add(1));
            Ok::<_, &str>(())
        });
        assert_eq!(outcome, CircuitOutcome::ClockMovedBackward);
        assert_eq!(calls.get(), 0);
    }

    #[test]
    fn zero_configuration_is_rejected() {
        assert!(matches!(
            CircuitBreakingHandler::new(0, 10),
            Err(CircuitConfigError::ZeroThreshold)
        ));
        assert!(matches!(
            CircuitBreakingHandler::new(1, 0),
            Err(CircuitConfigError::ZeroCooldown)
        ));
    }
}
