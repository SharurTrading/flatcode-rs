//! Bounded most-recently used destinations.
use std::{collections::VecDeque, num::NonZeroUsize};

/// A unique list ordered from most recently visited to oldest.
#[derive(Debug)]
pub struct RecentDestinations<T> {
    capacity: NonZeroUsize,
    entries: VecDeque<T>,
}

impl<T: PartialEq> RecentDestinations<T> {
    /// Creates an empty list with a positive capacity.
    #[must_use]
    pub const fn new(capacity: NonZeroUsize) -> Self {
        Self {
            capacity,
            entries: VecDeque::new(),
        }
    }

    /// Moves the supplied destination to the front, evicting the oldest if necessary.
    pub fn record(&mut self, destination: T) {
        self.remove(&destination);
        if self.entries.len() == self.capacity.get() {
            self.entries.pop_back();
        }
        self.entries.push_front(destination);
    }

    /// Removes a destination, returning whether it was present.
    pub fn remove(&mut self, destination: &T) -> bool {
        let Some(index) = self.entries.iter().position(|entry| entry == destination) else {
            return false;
        };
        self.entries.remove(index).is_some()
    }

    /// Iterates from most recent to least recent.
    pub fn entries(&self) -> impl Iterator<Item = &T> {
        self.entries.iter()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn revisiting_moves_entry_to_front_without_duplicate() {
        let mut recent = RecentDestinations::new(NonZeroUsize::new(2).unwrap());
        recent.record("notes");
        recent.record("settings");
        recent.record("notes");
        assert_eq!(
            recent.entries().copied().collect::<Vec<_>>(),
            ["notes", "settings"]
        );
        recent.record("terminal");
        assert_eq!(
            recent.entries().copied().collect::<Vec<_>>(),
            ["terminal", "notes"]
        );
    }
    #[test]
    fn removing_missing_entry_preserves_order() {
        let mut recent = RecentDestinations::new(NonZeroUsize::MIN);
        recent.record(42);
        assert!(!recent.remove(&1));
        assert!(recent.remove(&42));
        assert_eq!(recent.entries().next(), None);
    }
}
