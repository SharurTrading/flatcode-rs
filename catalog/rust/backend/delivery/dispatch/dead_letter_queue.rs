//! Bounded failed-delivery retention with recoverable redrive.

use std::{collections::VecDeque, num::NonZeroUsize};

/// A message and its last observed delivery failure.
#[derive(Debug, PartialEq, Eq)]
pub struct DeadLetter<T, E> {
    /// Original message payload.
    pub message: T,
    /// Number of attempted deliveries.
    pub attempts: u64,
    /// Last observed rejection or failure.
    pub reason: E,
}

/// A bounded in-memory queue of failed messages, preserving arrival order.
#[derive(Debug)]
pub struct DeadLetterQueue<T, E> {
    entries: VecDeque<DeadLetter<T, E>>,
    capacity: NonZeroUsize,
}

impl<T, E> DeadLetterQueue<T, E> {
    /// Creates an empty queue with a fixed retention bound.
    #[must_use]
    pub fn new(capacity: NonZeroUsize) -> Self {
        Self {
            entries: VecDeque::new(),
            capacity,
        }
    }

    /// Retains a failed message without silently evicting older failures.
    ///
    /// # Errors
    /// Returns the entire original dead letter when full.
    pub fn retain(&mut self, letter: DeadLetter<T, E>) -> Result<(), DeadLetter<T, E>> {
        if self.entries.len() == self.capacity.get() {
            return Err(letter);
        }
        self.entries.push_back(letter);
        Ok(())
    }

    /// Attempts to re-admit the oldest letter.
    ///
    /// An empty queue yields false. On rejected redrive the caller must return
    /// the letter unchanged together with its error, and the queue restores it
    /// to the front. The callback must not panic.
    ///
    /// # Errors
    /// Propagates the redrive admission error, preserving the dead letter.
    pub fn redrive<R>(
        &mut self,
        admit: impl FnOnce(DeadLetter<T, E>) -> Result<(), (DeadLetter<T, E>, R)>,
    ) -> Result<bool, R> {
        let Some(letter) = self.entries.pop_front() else {
            return Ok(false);
        };
        match admit(letter) {
            Ok(()) => Ok(true),
            Err((letter, error)) => {
                self.entries.push_front(letter);
                Err(error)
            }
        }
    }

    /// Inspects retained letters in arrival order.
    pub fn entries(&self) -> impl Iterator<Item = &DeadLetter<T, E>> {
        self.entries.iter()
    }

    /// Removes the oldest retained letter for explicit discard or transfer.
    pub fn pop(&mut self) -> Option<DeadLetter<T, E>> {
        self.entries.pop_front()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn failed_redrive_retains_messages_and_success_removes_oldest() {
        let letter = |message| DeadLetter {
            message,
            attempts: 2,
            reason: "timeout",
        };
        let mut queue = DeadLetterQueue::new(NonZeroUsize::new(2).expect("nonzero test input"));
        queue
            .retain(letter("a"))
            .expect("dead letter queue has space");
        queue
            .retain(letter("b"))
            .expect("dead letter queue has space");
        assert_eq!(queue.retain(letter("c")), Err(letter("c")));
        assert_eq!(
            queue.redrive(|entry| Err((entry, "output full"))),
            Err("output full")
        );
        assert_eq!(
            queue
                .entries()
                .map(|entry| entry.message)
                .collect::<Vec<_>>(),
            ["a", "b"]
        );
        assert_eq!(
            queue.redrive(|entry| {
                assert_eq!(entry, letter("a"));
                Ok::<_, (_, ())>(())
            }),
            Ok(true)
        );
        assert_eq!(queue.pop(), Some(letter("b")));
        assert_eq!(queue.redrive(|_| Ok::<_, (_, ())>(())), Ok(false));
    }
}
