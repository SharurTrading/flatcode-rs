//! Send the longest currently admissible FIFO prefix through a bounded synchronous channel without blocking.

use std::{
    collections::VecDeque,
    sync::mpsc::{SyncSender, TrySendError},
};

/// Why prefix submission stopped.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SubmissionStop {
    /// Every supplied value was admitted.
    Complete,
    /// Channel had no immediate capacity.
    Full,
    /// Receiver disconnected.
    Disconnected,
}

/// Result of nonblocking prefix submission.
#[derive(Debug, PartialEq, Eq)]
pub struct Submission<T> {
    /// Number of values accepted by the channel.
    pub accepted: usize,
    /// Original unaccepted suffix.
    pub remaining: VecDeque<T>,
    /// Admission stop reason.
    pub stop: SubmissionStop,
}

/// Submit ready values in order and return all values not admitted.
#[must_use]
pub fn submit_ready_prefix<T>(sender: &SyncSender<T>, mut pending: VecDeque<T>) -> Submission<T> {
    let mut accepted = 0_usize;
    while let Some(value) = pending.pop_front() {
        match sender.try_send(value) {
            Ok(()) => accepted = accepted.saturating_add(1),
            Err(TrySendError::Full(value)) => {
                pending.push_front(value);
                return Submission {
                    accepted,
                    remaining: pending,
                    stop: SubmissionStop::Full,
                };
            }
            Err(TrySendError::Disconnected(value)) => {
                pending.push_front(value);
                return Submission {
                    accepted,
                    remaining: pending,
                    stop: SubmissionStop::Disconnected,
                };
            }
        }
    }
    Submission {
        accepted,
        remaining: pending,
        stop: SubmissionStop::Complete,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn returns_unaccepted_suffix_in_order_when_channel_fills() {
        let (sender, receiver) = std::sync::mpsc::sync_channel(1);
        let first = submit_ready_prefix(
            &sender,
            VecDeque::from([String::from("a"), String::from("b"), String::from("c")]),
        );
        assert_eq!(first.accepted, 1);
        assert_eq!(first.stop, SubmissionStop::Full);
        assert_eq!(
            first.remaining,
            VecDeque::from([String::from("b"), String::from("c")])
        );
        assert_eq!(receiver.try_recv().expect("first"), "a");
        let second = submit_ready_prefix(&sender, first.remaining);
        assert_eq!(second.accepted, 1);
        assert_eq!(second.remaining, VecDeque::from([String::from("c")]));
        assert_eq!(receiver.try_recv().expect("second"), "b");
    }

    #[test]
    fn distinguishes_disconnection_from_full_capacity() {
        let (sender, receiver) = std::sync::mpsc::sync_channel(2);
        drop(receiver);
        let result = submit_ready_prefix(&sender, VecDeque::from([1, 2]));
        assert_eq!(
            result,
            Submission {
                accepted: 0,
                remaining: VecDeque::from([1, 2]),
                stop: SubmissionStop::Disconnected
            }
        );
    }
}
