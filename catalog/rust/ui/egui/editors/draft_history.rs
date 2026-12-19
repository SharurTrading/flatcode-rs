//! Bounded draft undo and redo with explicit coalescing of adjacent edits.

use std::{collections::VecDeque, mem, num::NonZeroUsize};

/// Draft editor history. Capacity counts undoable transactions.
#[derive(Debug)]
pub struct DraftHistory<T> {
    current: T,
    undo: VecDeque<T>,
    redo: Vec<T>,
    capacity: NonZeroUsize,
    group: Option<u64>,
}

impl<T: PartialEq> DraftHistory<T> {
    /// Starts with an initial draft.
    pub fn new(initial: T, capacity: NonZeroUsize) -> Self {
        Self {
            current: initial,
            undo: VecDeque::new(),
            redo: Vec::new(),
            capacity,
            group: None,
        }
    }

    /// Records an edit, merging successive edits carrying the same nonempty group identifier.
    ///
    /// Passing None starts a distinct undoable transaction. Undo and redo break coalescing.
    pub fn edit(&mut self, draft: T, group: Option<u64>) {
        if self.current == draft {
            return;
        }
        let previous = mem::replace(&mut self.current, draft);
        if group.is_none() || self.group != group {
            if self.undo.len() == self.capacity.get() {
                self.undo.pop_front();
            }
            self.undo.push_back(previous);
        }
        self.redo.clear();
        self.group = group;
    }

    /// Ends the current coalescing group without recording a change.
    pub const fn finish_group(&mut self) {
        self.group = None;
    }

    /// Restores the preceding draft when available.
    pub fn undo(&mut self) -> Option<&T> {
        let previous = self.undo.pop_back()?;
        self.redo.push(mem::replace(&mut self.current, previous));
        self.finish_group();
        Some(&self.current)
    }

    /// Restores the next draft when available.
    pub fn redo(&mut self) -> Option<&T> {
        let next = self.redo.pop()?;
        self.undo.push_back(mem::replace(&mut self.current, next));
        self.finish_group();
        Some(&self.current)
    }

    /// Borrows the current draft.
    #[must_use]
    pub const fn current(&self) -> &T {
        &self.current
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn adjacent_typing_edits_coalesce_and_new_edits_invalidate_redo() {
        let mut draft = DraftHistory::new("", NonZeroUsize::new(3).unwrap());
        draft.edit("a", Some(1));
        draft.edit("ab", Some(1));
        draft.edit("abc", Some(1));
        assert_eq!(draft.undo(), Some(&""));
        assert_eq!(draft.redo(), Some(&"abc"));
        draft.undo();
        draft.edit("delta", Some(1));
        assert_eq!(draft.redo(), None);
        assert_eq!(draft.current(), &"delta");
    }

    #[test]
    fn completed_group_and_capacity_bound_undo_transactions() {
        let mut draft = DraftHistory::new(0, NonZeroUsize::new(2).unwrap());
        draft.edit(1, Some(7));
        draft.finish_group();
        draft.edit(2, Some(7));
        draft.edit(3, None);
        assert_eq!(draft.undo(), Some(&2));
        assert_eq!(draft.undo(), Some(&1));
        assert_eq!(draft.undo(), None);
    }
}
