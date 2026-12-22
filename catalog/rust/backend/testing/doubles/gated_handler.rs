//! A scripted handler double whose calls wait for a latch to open.
//!
//! Pair a [`FakeHandler`] with a [`CountDownLatch`] when a test must hold
//! a handler call in flight — for example to prove a caller times out,
//! queues behind the call, or proceeds only after a release.

use std::fmt;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use crate::countdown_latch::CountDownLatch;
use crate::fake_handler::FakeHandler;

/// Why a gated handler call did not produce a scripted response.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum GateError<E> {
    /// The latch did not reach zero within the configured timeout.
    ///
    /// The input was not recorded and no scripted response was consumed.
    TimedOut,
    /// The gate opened and the scripted handler returned this error.
    Handler(E),
}

impl<E: fmt::Display> fmt::Display for GateError<E> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::TimedOut => formatter.write_str("gated handler timed out waiting for release"),
            Self::Handler(error) => write!(formatter, "gated handler failed: {error}"),
        }
    }
}

impl<E: fmt::Display + fmt::Debug> std::error::Error for GateError<E> {}

/// A thread-shareable scripted handler blocked by a countdown latch.
///
/// `handle` takes `&self`, so the handler can sit behind an `Arc` and be
/// called from worker threads while the test thread releases the latch.
/// Calls that time out at the gate are deliberately not recorded and
/// consume no scripted response: as far as the script is concerned, they
/// never arrived. Once the latch reaches zero it stays open, so later
/// calls proceed immediately. As a test double it recovers from mutex
/// poisoning, matching the latch: a panicking test thread should fail
/// its own test, not wedge every other thread.
pub struct GatedHandler<I, R, E> {
    inner: Mutex<FakeHandler<I, R, E>>,
    latch: CountDownLatch,
    wait_timeout: Duration,
}

impl<I, R, E: Clone> GatedHandler<I, R, E> {
    /// Creates a gated handler replaying `responses` front to back.
    ///
    /// After the last scripted response, every call returns a clone of
    /// `exhausted_error`. The latch starts at `latch_count`, so zero
    /// creates an already-open gate. Each `handle` call waits at most
    /// `wait_timeout` for the gate to open.
    #[must_use]
    pub fn new(
        responses: Vec<Result<R, E>>,
        exhausted_error: E,
        latch_count: usize,
        wait_timeout: Duration,
    ) -> Self {
        Self {
            inner: Mutex::new(FakeHandler::new(responses, exhausted_error)),
            latch: CountDownLatch::new(latch_count),
            wait_timeout,
        }
    }

    /// Waits for the gate, then records `input` and replays one response.
    ///
    /// # Errors
    /// Returns [`GateError::TimedOut`] without recording the input when
    /// the latch does not reach zero within the configured timeout, and
    /// [`GateError::Handler`] for the scripted handler's own errors.
    pub fn handle(&self, input: I) -> Result<R, GateError<E>> {
        if !self.latch.wait_until_zero(self.wait_timeout) {
            return Err(GateError::TimedOut);
        }
        self.lock_inner().handle(input).map_err(GateError::Handler)
    }

    /// Counts the latch down by one and returns the remaining count.
    ///
    /// Reaching zero releases every waiting call; counting down at zero
    /// is harmless.
    pub fn release_one(&self) -> usize {
        self.latch.count_down()
    }

    /// Returns the latch count: releases still needed to open the gate.
    #[must_use]
    pub fn latch_count(&self) -> usize {
        self.latch.count()
    }

    /// Returns whether the gate is open for new calls.
    #[must_use]
    pub fn is_open(&self) -> bool {
        self.latch.is_zero()
    }

    /// Returns how many calls passed the gate and were recorded.
    #[must_use]
    pub fn call_count(&self) -> usize {
        self.lock_inner().call_count()
    }

    /// Returns how many scripted responses have not been consumed yet.
    #[must_use]
    pub fn remaining_responses(&self) -> usize {
        self.lock_inner().remaining_responses()
    }

    /// Locks the scripted handler, recovering a poisoned guard.
    fn lock_inner(&self) -> MutexGuard<'_, FakeHandler<I, R, E>> {
        self.inner.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl<I: Clone, R, E: Clone> GatedHandler<I, R, E> {
    /// Returns a clone of every recorded input in call order.
    ///
    /// Inputs are cloned because the recording sits behind the handler's
    /// lock and cannot be borrowed past it.
    #[must_use]
    pub fn calls(&self) -> Vec<I> {
        self.lock_inner().calls().to_vec()
    }
}

impl<I, R, E> fmt::Debug for GatedHandler<I, R, E> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("GatedHandler")
            .field("latch_count", &self.latch.count())
            .field("wait_timeout", &self.wait_timeout)
            .finish_non_exhaustive()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;
    use std::thread;

    #[test]
    fn open_gate_handles_immediately_and_records_the_input() {
        let handler: GatedHandler<&str, u32, &str> =
            GatedHandler::new(vec![Ok(1)], "unscripted", 0, Duration::from_millis(20));
        assert!(handler.is_open());
        assert_eq!(handler.handle("ping"), Ok(1));
        assert_eq!(handler.calls(), vec!["ping"]);
        assert_eq!(handler.call_count(), 1);
        assert_eq!(handler.remaining_responses(), 0);
    }

    #[test]
    fn timed_out_call_is_not_recorded_and_consumes_no_response() {
        let handler: GatedHandler<&str, u32, &str> =
            GatedHandler::new(vec![Ok(1)], "unscripted", 1, Duration::from_millis(20));
        assert!(!handler.is_open());
        assert_eq!(handler.handle("early"), Err(GateError::TimedOut));
        assert_eq!(handler.call_count(), 0);
        assert_eq!(handler.calls(), Vec::<&str>::new());
        assert_eq!(handler.remaining_responses(), 1);
        assert_eq!(handler.release_one(), 0);
        assert_eq!(handler.handle("after"), Ok(1));
        assert_eq!(handler.calls(), vec!["after"]);
    }

    #[test]
    fn blocked_thread_proceeds_once_the_latch_is_released() {
        let handler = Arc::new(GatedHandler::new(
            vec![Ok("done")],
            "unscripted",
            1,
            Duration::from_secs(5),
        ));
        let worker_handler = Arc::clone(&handler);
        let worker = thread::spawn(move || worker_handler.handle("job"));
        assert_eq!(handler.call_count(), 0);
        assert_eq!(handler.latch_count(), 1);
        assert_eq!(handler.release_one(), 0);
        assert_eq!(worker.join().expect("worker thread finishes"), Ok("done"));
        assert_eq!(handler.calls(), vec!["job"]);
        assert!(handler.is_open());
    }

    #[test]
    fn scripted_errors_are_wrapped_as_handler_errors() {
        let handler: GatedHandler<u8, u8, &str> = GatedHandler::new(
            vec![Err("boom")],
            "unscripted",
            0,
            Duration::from_millis(20),
        );
        assert_eq!(handler.handle(1), Err(GateError::Handler("boom")));
        assert_eq!(handler.call_count(), 1);
        assert_eq!(handler.calls(), vec![1]);
    }

    #[test]
    fn exhausted_script_repeats_the_exhausted_error_after_release() {
        let handler: GatedHandler<u8, u8, String> = GatedHandler::new(
            Vec::new(),
            String::from("no more script"),
            1,
            Duration::from_millis(20),
        );
        assert_eq!(handler.handle(1), Err(GateError::TimedOut));
        assert_eq!(handler.release_one(), 0);
        assert_eq!(
            handler.handle(2),
            Err(GateError::Handler(String::from("no more script")))
        );
        assert_eq!(handler.calls(), vec![2]);
    }

    #[test]
    fn release_one_counts_down_and_extra_releases_are_harmless() {
        let handler: GatedHandler<u8, u8, &str> =
            GatedHandler::new(vec![Ok(3)], "unscripted", 2, Duration::from_millis(20));
        assert_eq!(handler.latch_count(), 2);
        assert_eq!(handler.release_one(), 1);
        assert!(!handler.is_open());
        assert_eq!(handler.handle(1), Err(GateError::TimedOut));
        assert_eq!(handler.release_one(), 0);
        assert_eq!(handler.release_one(), 0);
        assert!(handler.is_open());
        assert_eq!(handler.handle(1), Ok(3));
    }
}
