//! Bounded undo and redo history around one current value.

use std::collections::VecDeque;
use std::fmt;

/// An undo history must retain at least one previous value.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ZeroCapacity;

impl fmt::Display for ZeroCapacity {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("undo capacity must be positive")
    }
}

impl std::error::Error for ZeroCapacity {}

/// A current value with bounded undo depth and a redo branch.
///
/// Recording a new value clears the redo branch, matching editor behavior.
/// When the undo depth would exceed capacity, the oldest previous value is
/// forgotten and can no longer be reached.
///
/// ```
/// use app_components::undo_history::UndoHistory;
/// let mut history = UndoHistory::new(1, 2)?;
/// history.record(2);
/// assert_eq!(history.undo(), Some(&1));
/// assert_eq!(history.redo(), Some(&2));
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UndoHistory<T> {
    capacity: usize,
    current: T,
    undo: VecDeque<T>,
    redo: VecDeque<T>,
}

impl<T: Clone> UndoHistory<T> {
    /// Creates a history starting at `initial`.
    ///
    /// `capacity` bounds how many previous values undo can reach.
    ///
    /// # Errors
    /// Returns [`ZeroCapacity`] when `capacity` is zero.
    pub fn new(initial: T, capacity: usize) -> Result<Self, ZeroCapacity> {
        if capacity == 0 {
            return Err(ZeroCapacity);
        }
        Ok(Self {
            capacity,
            current: initial,
            undo: VecDeque::new(),
            redo: VecDeque::new(),
        })
    }

    /// Borrows the current value.
    #[must_use]
    pub const fn current(&self) -> &T {
        &self.current
    }

    /// Makes `next` current, keeping the replaced value reachable by undo.
    ///
    /// Any redo branch is discarded. The oldest previous value is evicted
    /// when the undo depth would exceed capacity.
    pub fn record(&mut self, next: T) {
        let previous = std::mem::replace(&mut self.current, next);
        self.push_undo(previous);
        self.redo.clear();
    }

    /// Steps back to the previous value, or returns `None` at the start.
    ///
    /// The value being left becomes reachable by redo.
    pub fn undo(&mut self) -> Option<&T> {
        let previous = self.undo.pop_back()?;
        let leaving = std::mem::replace(&mut self.current, previous);
        self.redo.push_back(leaving);
        Some(&self.current)
    }

    /// Steps forward to the next redo value, or returns `None` if absent.
    pub fn redo(&mut self) -> Option<&T> {
        let next = self.redo.pop_back()?;
        let leaving = std::mem::replace(&mut self.current, next);
        self.push_undo(leaving);
        Some(&self.current)
    }

    /// Returns whether an undo step is available.
    #[must_use]
    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }

    /// Returns whether a redo step is available.
    #[must_use]
    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }

    /// Returns how many undo steps are currently available.
    #[must_use]
    pub fn undo_depth(&self) -> usize {
        self.undo.len()
    }

    /// Returns how many redo steps are currently available.
    #[must_use]
    pub fn redo_depth(&self) -> usize {
        self.redo.len()
    }

    fn push_undo(&mut self, value: T) {
        self.undo.push_back(value);
        while self.undo.len() > self.capacity {
            self.undo.pop_front();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_zero_capacity() {
        assert!(matches!(UndoHistory::new(0, 0), Err(ZeroCapacity)));
        assert!(ZeroCapacity.to_string().contains("positive"));
    }

    #[test]
    fn fresh_history_has_nowhere_to_step() {
        let mut history = UndoHistory::new(10, 3).expect("positive capacity");
        assert_eq!(*history.current(), 10);
        assert!(!history.can_undo());
        assert!(!history.can_redo());
        assert_eq!(history.undo(), None);
        assert_eq!(history.redo(), None);
        assert_eq!(*history.current(), 10);
    }

    #[test]
    fn undo_and_redo_roundtrip_through_recorded_values() {
        let mut history = UndoHistory::new(1, 3).expect("positive capacity");
        history.record(2);
        history.record(3);
        assert_eq!(history.undo_depth(), 2);

        assert_eq!(history.undo(), Some(&2));
        assert_eq!(history.redo_depth(), 1);
        assert_eq!(history.undo(), Some(&1));
        assert_eq!(history.undo(), None);
        assert_eq!(history.redo(), Some(&2));
        assert_eq!(history.redo(), Some(&3));
        assert_eq!(history.redo(), None);
        assert_eq!(*history.current(), 3);
        assert_eq!(history.undo_depth(), 2);
    }

    #[test]
    fn record_after_undo_clears_the_redo_branch() {
        let mut history = UndoHistory::new(1, 3).expect("positive capacity");
        history.record(2);
        assert_eq!(history.undo(), Some(&1));
        assert!(history.can_redo());

        history.record(9);

        assert!(!history.can_redo());
        assert_eq!(history.redo(), None);
        assert_eq!(*history.current(), 9);
        assert_eq!(history.undo(), Some(&1));
        assert_eq!(history.redo(), Some(&9));
    }

    #[test]
    fn capacity_evicts_the_oldest_previous_value() {
        let mut history = UndoHistory::new(0, 2).expect("positive capacity");
        history.record(1);
        history.record(2);
        history.record(3);
        assert_eq!(history.undo_depth(), 2);

        assert_eq!(history.undo(), Some(&2));
        assert_eq!(history.undo(), Some(&1));
        assert_eq!(history.undo(), None);
        assert_eq!(*history.current(), 1);
    }

    #[test]
    fn failed_undo_and_redo_leave_state_unchanged() {
        let mut history = UndoHistory::new(String::from("only"), 1).expect("positive capacity");
        assert_eq!(history.undo(), None);
        assert_eq!(history.redo(), None);
        assert_eq!(history.current(), "only");
        assert_eq!(history.undo_depth(), 0);
        assert_eq!(history.redo_depth(), 0);

        history.record(String::from("next"));
        assert_eq!(history.undo().map(String::as_str), Some("only"));
        assert_eq!(history.undo(), None);
        assert_eq!(history.current(), "only");
        assert_eq!(history.redo_depth(), 1);
    }
}
