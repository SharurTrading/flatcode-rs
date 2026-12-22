//! Bounded undo/redo command stack with optional adjacent coalescing.
//!
//! ```rust
//! use app_components::command_undo_stack::CommandUndoStack;
//!
//! let mut history = CommandUndoStack::new(4);
//! history.push("v0", "v1", Some("typing"));
//! history.push("v1", "v2", Some("typing")); // coalesces into ("v0", "v2")
//! assert_eq!(history.undo_len(), 1);
//! assert_eq!(history.undo(), Some(&"v0"));
//! assert_eq!(history.redo(), Some(&"v2"));
//! ```

use std::collections::VecDeque;

/// Entry evicted when pushing into a full undo stack.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HistoryEntry<T, K> {
    /// Value applied when undoing this step.
    pub undo: T,
    /// Value applied when redoing this step.
    pub redo: T,
    /// Optional key used to coalesce adjacent edits.
    pub coalesce_key: Option<K>,
}

/// Bounded reversible command history supporting optional adjacent coalescing
/// and automatic redo truncation on divergent pushes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CommandUndoStack<T, K> {
    max_depth: usize,
    undo_stack: VecDeque<HistoryEntry<T, K>>,
    redo_stack: Vec<HistoryEntry<T, K>>,
}

impl<T, K> CommandUndoStack<T, K> {
    /// Creates an empty stack retaining at most `max_depth` undo steps.
    #[must_use]
    pub fn new(max_depth: usize) -> Self {
        Self {
            max_depth,
            undo_stack: VecDeque::new(),
            redo_stack: Vec::new(),
        }
    }

    /// Pushes a reversible `(undo, redo)` step and truncates any redo history.
    ///
    /// When `coalesce_key` is `Some(k)` and matches the top undo entry's key,
    /// the top entry keeps its original `undo` value and adopts the new `redo`
    /// value without consuming another slot. Otherwise, if the stack is at
    /// `max_depth`, the oldest entry is evicted and returned.
    pub fn push(&mut self, undo: T, redo: T, coalesce_key: Option<K>) -> Option<HistoryEntry<T, K>>
    where
        K: Eq,
    {
        self.redo_stack.clear();
        if self.max_depth == 0 {
            return Some(HistoryEntry {
                undo,
                redo,
                coalesce_key,
            });
        }
        if let Some(ref key) = coalesce_key
            && let Some(top) = self.undo_stack.back_mut()
            && top.coalesce_key.as_ref() == Some(key)
        {
            top.redo = redo;
            return None;
        }
        let evicted = if self.undo_stack.len() == self.max_depth {
            self.undo_stack.pop_front()
        } else {
            None
        };
        self.undo_stack.push_back(HistoryEntry {
            undo,
            redo,
            coalesce_key,
        });
        evicted
    }

    /// Moves the newest undo step onto the redo stack and returns its `undo`
    /// payload for the caller to apply.
    pub fn undo(&mut self) -> Option<&T> {
        let entry = self.undo_stack.pop_back()?;
        self.redo_stack.push(entry);
        self.redo_stack.last().map(|step| &step.undo)
    }

    /// Moves the newest redo step back onto the undo stack and returns its
    /// `redo` payload for the caller to apply.
    pub fn redo(&mut self) -> Option<&T> {
        let entry = self.redo_stack.pop()?;
        self.undo_stack.push_back(entry);
        self.undo_stack.back().map(|step| &step.redo)
    }

    /// Removes all undo and redo entries while preserving `max_depth`.
    pub fn clear(&mut self) {
        self.undo_stack.clear();
        self.redo_stack.clear();
    }

    /// Returns the configured maximum number of retained undo steps.
    #[must_use]
    pub const fn max_depth(&self) -> usize {
        self.max_depth
    }

    /// Returns the number of available undo steps.
    #[must_use]
    pub fn undo_len(&self) -> usize {
        self.undo_stack.len()
    }

    /// Returns the number of available redo steps.
    #[must_use]
    pub fn redo_len(&self) -> usize {
        self.redo_stack.len()
    }

    /// Returns whether at least one undo step is available.
    #[must_use]
    pub fn can_undo(&self) -> bool {
        !self.undo_stack.is_empty()
    }

    /// Returns whether at least one redo step is available.
    #[must_use]
    pub fn can_redo(&self) -> bool {
        !self.redo_stack.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn coalesces_adjacent_matching_keys_and_breaks_on_none_or_other_key() {
        let mut stack = CommandUndoStack::new(5);
        assert_eq!(stack.push(0, 1, Some("k1")), None);
        assert_eq!(stack.push(1, 2, Some("k1")), None);
        assert_eq!(stack.undo_len(), 1);
        assert_eq!(stack.push(2, 3, None), None);
        assert_eq!(stack.push(3, 4, Some("k1")), None);
        assert_eq!(stack.undo_len(), 3);
        assert_eq!(stack.undo(), Some(&3));
        assert_eq!(stack.undo(), Some(&2));
        assert_eq!(stack.undo(), Some(&0));
        assert_eq!(stack.undo(), None);
        assert_eq!(stack.redo(), Some(&2));
        assert_eq!(stack.redo(), Some(&3));
        assert_eq!(stack.redo(), Some(&4));
        assert_eq!(stack.redo(), None);
    }

    #[test]
    fn truncates_redo_on_divergent_push_and_evicts_oldest_when_full() {
        let mut stack = CommandUndoStack::new(2);
        assert_eq!(stack.push(0, 1, Some("a")), None);
        assert_eq!(stack.push(1, 2, Some("b")), None);
        let evicted = stack.push(2, 3, Some("c"));
        assert_eq!(
            evicted,
            Some(HistoryEntry {
                undo: 0,
                redo: 1,
                coalesce_key: Some("a"),
            })
        );
        assert_eq!(stack.undo_len(), 2);
        assert_eq!(stack.undo(), Some(&2));
        assert_eq!(stack.redo_len(), 1);
        assert_eq!(stack.push(2, 99, Some("d")), None);
        assert_eq!(stack.redo_len(), 0);
        assert!(!stack.can_redo());
        assert_eq!(stack.redo(), None);
        stack.clear();
        assert_eq!(stack.undo_len(), 0);
        assert_eq!(stack.max_depth(), 2);
    }

    #[test]
    fn zero_capacity_stack_returns_pushed_entry_and_clears_redo() {
        let mut stack = CommandUndoStack::<i32, &str>::new(0);
        assert_eq!(
            stack.push(1, 2, None),
            Some(HistoryEntry {
                undo: 1,
                redo: 2,
                coalesce_key: None,
            })
        );
        assert!(!stack.can_undo());
        assert!(!stack.can_redo());
        assert_eq!(stack.undo(), None);
        assert_eq!(stack.redo(), None);
    }
}
