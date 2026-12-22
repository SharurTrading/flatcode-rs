//! Bounded immediate retries with dead-letter retention on exhaustion.

use std::fmt;
use std::num::NonZeroUsize;

use crate::dead_letter_queue::{DeadLetter, DeadLetterQueue};

/// A dispatcher must attempt delivery at least once.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ZeroAttempts;

impl fmt::Display for ZeroAttempts {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("max attempts must be positive")
    }
}

impl std::error::Error for ZeroAttempts {}

/// Outcome of dispatching one item.
#[derive(Debug, PartialEq, Eq)]
pub enum DispatchOutcome<T, E> {
    /// The item was delivered; `attempts` counts sends used, from 1.
    Delivered {
        /// Number of sends performed, including the successful one.
        attempts: usize,
    },
    /// Every attempt failed and the item is retained as a dead letter.
    DeadLettered {
        /// Number of sends performed, equal to the attempt limit.
        attempts: usize,
    },
    /// Every attempt failed and the dead-letter queue was full.
    Rejected {
        /// The undelivered item, returned for caller handling.
        item: T,
        /// Error from the final send attempt.
        error: E,
        /// Number of sends performed, equal to the attempt limit.
        attempts: usize,
    },
}

/// Sends items with immediate retries up to a fixed attempt limit.
///
/// Only the final error is kept: on exhaustion the item is retained
/// as a `DeadLetter` with that error and the attempts used, or, when
/// the dead-letter queue is full, returned to the caller as rejected.
/// Retry timing and backoff are the caller's concern.
#[derive(Debug)]
pub struct RetryingDispatcher<T, E> {
    max_attempts: usize,
    dead_letters: DeadLetterQueue<T, E>,
}

impl<T, E> RetryingDispatcher<T, E> {
    /// Creates a dispatcher with a positive attempt limit per item.
    ///
    /// # Errors
    /// Returns an error if `max_attempts` is zero.
    pub fn new(
        max_attempts: usize,
        dead_letter_capacity: NonZeroUsize,
    ) -> Result<Self, ZeroAttempts> {
        if max_attempts == 0 {
            return Err(ZeroAttempts);
        }
        Ok(Self {
            max_attempts,
            dead_letters: DeadLetterQueue::new(dead_letter_capacity),
        })
    }

    /// Sends an item, retrying immediately until success or exhaustion.
    pub fn dispatch(
        &mut self,
        item: T,
        send: &mut impl FnMut(&T) -> Result<(), E>,
    ) -> DispatchOutcome<T, E> {
        let mut attempts = 0usize;
        loop {
            attempts = attempts.saturating_add(1);
            match send(&item) {
                Ok(()) => return DispatchOutcome::Delivered { attempts },
                Err(error) => {
                    if attempts >= self.max_attempts {
                        let letter = DeadLetter {
                            message: item,
                            attempts: u64::try_from(attempts).unwrap_or(u64::MAX),
                            reason: error,
                        };
                        return match self.dead_letters.retain(letter) {
                            Ok(()) => DispatchOutcome::DeadLettered { attempts },
                            Err(letter) => DispatchOutcome::Rejected {
                                item: letter.message,
                                error: letter.reason,
                                attempts,
                            },
                        };
                    }
                }
            }
        }
    }

    /// Returns how many dead letters are currently retained.
    #[must_use]
    pub fn dead_letter_count(&self) -> usize {
        self.dead_letters.entries().count()
    }

    /// Removes and returns the oldest retained dead letter, if any.
    pub fn pop_dead_letter(&mut self) -> Option<DeadLetter<T, E>> {
        self.dead_letters.pop()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    fn capacity(value: usize) -> NonZeroUsize {
        NonZeroUsize::new(value).expect("positive test capacity")
    }

    #[test]
    fn rejects_zero_max_attempts() {
        assert!(matches!(
            RetryingDispatcher::<String, String>::new(0, capacity(1)),
            Err(ZeroAttempts)
        ));
    }

    #[test]
    fn first_try_success_delivers_with_one_attempt() {
        let mut dispatcher =
            RetryingDispatcher::<String, &str>::new(3, capacity(2)).expect("positive attempts");
        let outcome = dispatcher.dispatch(String::from("hello"), &mut |_: &String| Ok(()));
        assert_eq!(outcome, DispatchOutcome::Delivered { attempts: 1 });
        assert_eq!(dispatcher.dead_letter_count(), 0);
    }

    #[test]
    fn success_on_third_attempt_reports_three_attempts() {
        let mut dispatcher = RetryingDispatcher::new(5, capacity(2)).expect("positive attempts");
        let calls = Cell::new(0usize);
        let outcome = dispatcher.dispatch(String::from("hello"), &mut |_: &String| {
            calls.set(calls.get().saturating_add(1));
            if calls.get() < 3 {
                Err("not yet")
            } else {
                Ok(())
            }
        });
        assert_eq!(outcome, DispatchOutcome::Delivered { attempts: 3 });
        assert_eq!(calls.get(), 3);
        assert_eq!(dispatcher.dead_letter_count(), 0);
    }

    #[test]
    fn exhaustion_dead_letters_with_the_final_error() {
        let mut dispatcher = RetryingDispatcher::new(3, capacity(2)).expect("positive attempts");
        let calls = Cell::new(0usize);
        let outcome = dispatcher.dispatch(String::from("hello"), &mut |_: &String| {
            calls.set(calls.get().saturating_add(1));
            Err(calls.get())
        });
        assert_eq!(outcome, DispatchOutcome::DeadLettered { attempts: 3 });
        assert_eq!(dispatcher.dead_letter_count(), 1);
        let letter = dispatcher
            .pop_dead_letter()
            .expect("one dead letter retained");
        assert_eq!(letter.message, "hello");
        assert_eq!(letter.attempts, 3);
        assert_eq!(letter.reason, 3);
        assert_eq!(dispatcher.dead_letter_count(), 0);
        assert_eq!(dispatcher.pop_dead_letter(), None);
    }

    #[test]
    fn full_dead_letter_queue_rejects_with_the_item_back() {
        let mut dispatcher = RetryingDispatcher::new(2, capacity(1)).expect("positive attempts");
        let first = dispatcher.dispatch(String::from("first"), &mut |_: &String| Err("down"));
        assert_eq!(first, DispatchOutcome::DeadLettered { attempts: 2 });
        let second =
            dispatcher.dispatch(String::from("second"), &mut |_: &String| Err("still down"));
        assert_eq!(
            second,
            DispatchOutcome::Rejected {
                item: String::from("second"),
                error: "still down",
                attempts: 2,
            }
        );
        assert_eq!(dispatcher.dead_letter_count(), 1);
        let letter = dispatcher
            .pop_dead_letter()
            .expect("first item still retained");
        assert_eq!(letter.message, "first");
        assert_eq!(letter.reason, "down");
    }

    #[test]
    fn single_attempt_limit_sends_exactly_once() {
        let mut dispatcher = RetryingDispatcher::new(1, capacity(1)).expect("positive attempts");
        let calls = Cell::new(0usize);
        let outcome = dispatcher.dispatch(7, &mut |_: &i32| {
            calls.set(calls.get().saturating_add(1));
            Err("nope")
        });
        assert_eq!(outcome, DispatchOutcome::DeadLettered { attempts: 1 });
        assert_eq!(calls.get(), 1);
    }
}
