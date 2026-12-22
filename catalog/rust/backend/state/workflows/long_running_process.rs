//! A long-running process awaiting keyed events, each with a deadline.

use std::collections::HashSet;
use std::hash::Hash;

use crate::workflow_deadline::WorkflowDeadlines;

/// Progress reported by one [`LongRunningProcess::record`] call.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProcessProgress {
    /// The event was never expected, or was already recorded.
    UnknownEvent,
    /// The event was recorded; this many events are still awaited.
    Recorded {
        /// Events still awaited after this one.
        remaining: usize,
    },
    /// This was the last awaited event; the process is complete.
    Completed,
    /// The process already completed; nothing was recorded.
    AlreadyCompleted,
}

/// State of a [`LongRunningProcess`] at one tick.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProcessState<E> {
    /// No event has ever been expected.
    Idle,
    /// Events are awaited and none is past its deadline.
    Waiting {
        /// Events still awaited.
        remaining: usize,
    },
    /// At least one awaited event is past its deadline.
    Overdue {
        /// The overdue events, in unspecified order.
        events: Vec<E>,
    },
    /// Every expected event was recorded.
    Completed,
}

/// Tracks awaited events and their deadlines until all of them arrive.
///
/// Deadlines live in a [`WorkflowDeadlines`] table keyed by the same event
/// key, so an event is overdue exactly when the caller's tick is strictly
/// past its deadline. Expecting an event again replaces its deadline.
/// Expecting an event after completion reopens the process.
///
/// ```
/// use app_components::long_running_process::{LongRunningProcess, ProcessProgress, ProcessState};
/// let mut process = LongRunningProcess::new();
/// process.expect("paid", 100);
/// process.expect("shipped", 200);
/// assert_eq!(process.record(&"paid"), ProcessProgress::Recorded { remaining: 1 });
/// assert_eq!(process.state(201), ProcessState::Overdue { events: vec!["shipped"] });
/// assert_eq!(process.record(&"shipped"), ProcessProgress::Completed);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug)]
pub struct LongRunningProcess<E: Eq + Hash + Clone> {
    deadlines: WorkflowDeadlines<E>,
    awaited: HashSet<E>,
    ever_expected: bool,
    completed: bool,
}

impl<E: Eq + Hash + Clone> Default for LongRunningProcess<E> {
    fn default() -> Self {
        Self::new()
    }
}

impl<E: Eq + Hash + Clone> LongRunningProcess<E> {
    /// Creates an idle process awaiting no events.
    #[must_use]
    pub fn new() -> Self {
        Self {
            deadlines: WorkflowDeadlines::new(),
            awaited: HashSet::new(),
            ever_expected: false,
            completed: false,
        }
    }

    /// Awaits `event` by `deadline_tick`, replacing any earlier deadline.
    ///
    /// Expecting after completion reopens the process around the new event.
    pub fn expect(&mut self, event: E, deadline_tick: u64) {
        self.deadlines.set_deadline(event.clone(), deadline_tick);
        self.awaited.insert(event);
        self.ever_expected = true;
        self.completed = false;
    }

    /// Records one awaited event's arrival and reports the progress.
    pub fn record(&mut self, event: &E) -> ProcessProgress {
        if self.completed {
            return ProcessProgress::AlreadyCompleted;
        }
        if !self.awaited.remove(event) {
            return ProcessProgress::UnknownEvent;
        }
        self.deadlines.clear(event);
        if self.awaited.is_empty() && self.ever_expected {
            self.completed = true;
            return ProcessProgress::Completed;
        }
        ProcessProgress::Recorded {
            remaining: self.awaited.len(),
        }
    }

    /// Returns the process state at `now_tick`.
    #[must_use]
    pub fn state(&self, now_tick: u64) -> ProcessState<E> {
        if self.completed {
            return ProcessState::Completed;
        }
        if !self.ever_expected || self.awaited.is_empty() {
            return ProcessState::Idle;
        }
        let overdue = self.deadlines.overdue_steps(now_tick);
        if overdue.is_empty() {
            ProcessState::Waiting {
                remaining: self.awaited.len(),
            }
        } else {
            ProcessState::Overdue { events: overdue }
        }
    }

    /// Returns whether every expected event has been recorded.
    #[must_use]
    pub const fn is_completed(&self) -> bool {
        self.completed
    }

    /// Returns how many events are still awaited.
    #[must_use]
    pub fn remaining(&self) -> usize {
        self.awaited.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fresh_process_is_idle_and_records_nothing() {
        let mut process = LongRunningProcess::<&str>::new();
        assert_eq!(process.state(0), ProcessState::Idle);
        assert!(!process.is_completed());
        assert_eq!(process.remaining(), 0);
        assert_eq!(process.record(&"paid"), ProcessProgress::UnknownEvent);
        assert_eq!(process.state(1_000), ProcessState::Idle);
    }

    fn two_events() -> LongRunningProcess<&'static str> {
        let mut process = LongRunningProcess::new();
        process.expect("paid", 100);
        process.expect("shipped", 200);
        process
    }

    #[test]
    fn recording_every_event_completes_the_process() {
        let mut process = two_events();
        assert_eq!(
            process.record(&"paid"),
            ProcessProgress::Recorded { remaining: 1 }
        );
        assert_eq!(process.state(50), ProcessState::Waiting { remaining: 1 });
        assert_eq!(process.record(&"shipped"), ProcessProgress::Completed);
        assert!(process.is_completed());
        assert_eq!(process.state(10_000), ProcessState::Completed);
        assert_eq!(process.record(&"paid"), ProcessProgress::AlreadyCompleted);
    }

    #[test]
    fn unknown_and_repeated_events_change_nothing() {
        let mut process = two_events();
        assert_eq!(process.record(&"refunded"), ProcessProgress::UnknownEvent);
        assert_eq!(
            process.record(&"paid"),
            ProcessProgress::Recorded { remaining: 1 }
        );
        assert_eq!(process.record(&"paid"), ProcessProgress::UnknownEvent);
        assert_eq!(process.remaining(), 1);
        assert!(!process.is_completed());
    }

    #[test]
    fn overdue_lists_only_awaited_events_past_deadline() {
        let mut process = two_events();
        assert_eq!(process.state(100), ProcessState::Waiting { remaining: 2 });
        assert_eq!(
            process.state(150),
            ProcessState::Overdue {
                events: vec!["paid"]
            }
        );
        assert_eq!(
            process.record(&"paid"),
            ProcessProgress::Recorded { remaining: 1 }
        );
        assert_eq!(process.state(150), ProcessState::Waiting { remaining: 1 });
        let ProcessState::Overdue { mut events } = process.state(201) else {
            panic!("shipped must be overdue");
        };
        events.sort_unstable();
        assert_eq!(events, vec!["shipped"]);
    }

    #[test]
    fn expecting_again_replaces_the_deadline() {
        let mut process = LongRunningProcess::new();
        process.expect("paid", 10);
        process.expect("paid", 500);
        assert_eq!(process.remaining(), 1);
        assert_eq!(process.state(100), ProcessState::Waiting { remaining: 1 });
        assert_eq!(process.record(&"paid"), ProcessProgress::Completed);
    }

    #[test]
    fn expecting_after_completion_reopens_the_process() {
        let mut process = LongRunningProcess::new();
        process.expect("paid", 10);
        assert_eq!(process.record(&"paid"), ProcessProgress::Completed);
        process.expect("reviewed", 20);
        assert!(!process.is_completed());
        assert_eq!(process.state(15), ProcessState::Waiting { remaining: 1 });
        assert_eq!(process.record(&"reviewed"), ProcessProgress::Completed);
        assert!(process.is_completed());
    }
}
