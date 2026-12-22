//! Run a handler once per attempt, scheduling retries by deadline backoff.

use crate::deadline_backoff::{DeadlineBackoff, DeadlineBackoffConfigError};

/// Outcome of one [`RetryingHandler::attempt`].
#[derive(Debug, PartialEq, Eq)]
pub enum AttemptOutcome<R, E> {
    /// The handler succeeded; no further attempts are needed.
    Done(R),
    /// The handler failed and a retry is scheduled. The caller waits
    /// until `tick` and calls `attempt` again; `error` is the failure to
    /// log or inspect meanwhile.
    RetryAt {
        /// Tick at which the next attempt should run.
        tick: u64,
        /// Error returned by the failed attempt.
        error: E,
    },
    /// The handler failed and no retry fits before the deadline. Carries
    /// the final attempt's error.
    Exhausted(E),
}

/// Wraps a fallible handler with [`DeadlineBackoff`] retry scheduling.
///
/// Each `attempt` runs the handler exactly once. This component never
/// sleeps or reads a clock: the caller supplies the tick each attempt
/// ran at and drives the wait until a returned retry tick itself.
#[derive(Debug)]
pub struct RetryingHandler {
    backoff: DeadlineBackoff,
}

impl RetryingHandler {
    /// Creates a handler whose retries back off from `first_delay_ticks`,
    /// capped at `max_delay_ticks`, with no attempt past `deadline_tick`.
    ///
    /// # Errors
    /// Returns the [`DeadlineBackoffConfigError`] if the first delay is
    /// zero or the maximum delay is below the first delay.
    pub fn new(
        first_delay_ticks: u64,
        max_delay_ticks: u64,
        deadline_tick: u64,
    ) -> Result<Self, DeadlineBackoffConfigError> {
        Ok(Self {
            backoff: DeadlineBackoff::new(first_delay_ticks, max_delay_ticks, deadline_tick)?,
        })
    }

    /// Runs `handler` once for an attempt made at `now_tick`.
    ///
    /// Success is `Done`. Failure asks the backoff for the next attempt
    /// tick: one that fits the deadline is `RetryAt`, otherwise the
    /// handler is `Exhausted` with that failure as the final error.
    pub fn attempt<R, E>(
        &mut self,
        now_tick: u64,
        handler: impl FnOnce() -> Result<R, E>,
    ) -> AttemptOutcome<R, E> {
        match handler() {
            Ok(value) => AttemptOutcome::Done(value),
            Err(error) => match self.backoff.next_attempt_tick(now_tick) {
                Some(tick) => AttemptOutcome::RetryAt { tick, error },
                None => AttemptOutcome::Exhausted(error),
            },
        }
    }

    /// Returns how many retries have been scheduled so far. Successful
    /// and exhausted attempts schedule none.
    #[must_use]
    pub const fn attempts_made(&self) -> u64 {
        self.backoff.attempts_made()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    #[test]
    fn rejects_invalid_backoff_configuration() {
        assert!(matches!(
            RetryingHandler::new(0, 10, 100),
            Err(DeadlineBackoffConfigError::ZeroFirstDelay)
        ));
        assert!(matches!(
            RetryingHandler::new(10, 9, 100),
            Err(DeadlineBackoffConfigError::MaximumBelowFirst)
        ));
    }

    #[test]
    fn success_is_done_and_schedules_nothing() {
        let mut handler = RetryingHandler::new(10, 100, 1_000).expect("valid configuration");
        let outcome: AttemptOutcome<i32, &str> = handler.attempt(0, || Ok(7));
        assert_eq!(outcome, AttemptOutcome::Done(7));
        assert_eq!(handler.attempts_made(), 0);
    }

    #[test]
    fn failure_schedules_a_retry_and_keeps_the_error() {
        let mut handler = RetryingHandler::new(10, 100, 1_000).expect("valid configuration");
        let outcome: AttemptOutcome<i32, &str> = handler.attempt(5, || Err("down"));
        assert_eq!(
            outcome,
            AttemptOutcome::RetryAt {
                tick: 15,
                error: "down"
            }
        );
        assert_eq!(handler.attempts_made(), 1);
        let outcome: AttemptOutcome<i32, &str> = handler.attempt(15, || Ok(3));
        assert_eq!(outcome, AttemptOutcome::Done(3));
        assert_eq!(handler.attempts_made(), 1);
    }

    #[test]
    fn retry_delay_doubles_up_to_the_maximum() {
        let mut handler = RetryingHandler::new(10, 25, 10_000).expect("valid configuration");
        let fail = || -> Result<(), ()> { Err(()) };
        assert_eq!(
            handler.attempt(0, fail),
            AttemptOutcome::RetryAt {
                tick: 10,
                error: ()
            }
        );
        assert_eq!(
            handler.attempt(10, fail),
            AttemptOutcome::RetryAt {
                tick: 30,
                error: ()
            }
        );
        assert_eq!(
            handler.attempt(30, fail),
            AttemptOutcome::RetryAt {
                tick: 55,
                error: ()
            }
        );
        assert_eq!(handler.attempts_made(), 3);
    }

    #[test]
    fn failure_past_the_deadline_is_exhausted_with_the_final_error() {
        let mut handler = RetryingHandler::new(10, 10, 20).expect("valid configuration");
        assert_eq!(
            handler.attempt(10, || Err::<(), &str>("first")),
            AttemptOutcome::RetryAt {
                tick: 20,
                error: "first"
            }
        );
        assert_eq!(
            handler.attempt(20, || Err::<(), &str>("final")),
            AttemptOutcome::Exhausted("final")
        );
        assert_eq!(handler.attempts_made(), 1);
    }

    #[test]
    fn each_attempt_runs_the_handler_exactly_once() {
        let mut handler = RetryingHandler::new(10, 100, 1_000).expect("valid configuration");
        let calls = Cell::new(0_u64);
        let outcome = handler.attempt(0, || {
            calls.set(calls.get().saturating_add(1));
            Err::<(), ()>(())
        });
        assert!(matches!(outcome, AttemptOutcome::RetryAt { .. }));
        assert_eq!(calls.get(), 1);
        let outcome = handler.attempt(10, || {
            calls.set(calls.get().saturating_add(1));
            Ok::<(), ()>(())
        });
        assert!(matches!(outcome, AttemptOutcome::Done(())));
        assert_eq!(calls.get(), 2);
    }
}
