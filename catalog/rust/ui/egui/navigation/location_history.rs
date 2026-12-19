//! Bounded backward and forward navigation for workspace locations.
use std::{collections::VecDeque, num::NonZeroUsize};

/// A bounded trail of visited destinations.
#[derive(Debug)]
pub struct LocationHistory<T> {
    entries: VecDeque<T>,
    cursor: usize,
    capacity: NonZeroUsize,
}

impl<T: PartialEq> LocationHistory<T> {
    /// Starts at the given location.
    pub fn new(initial: T, capacity: NonZeroUsize) -> Self {
        Self {
            entries: VecDeque::from([initial]),
            cursor: 0,
            capacity,
        }
    }

    /// Records a new location, discarding any forward history and evicting the oldest entry.
    pub fn visit(&mut self, location: T) {
        if self.current() == Some(&location) {
            return;
        }
        self.entries.truncate(self.cursor.saturating_add(1));
        if self.entries.len() == self.capacity.get() {
            self.entries.pop_front();
        }
        self.entries.push_back(location);
        self.cursor = self.entries.len().saturating_sub(1);
    }

    /// Returns the active destination.
    #[must_use]
    pub fn current(&self) -> Option<&T> {
        self.entries.get(self.cursor)
    }

    /// Whether a previous destination is available.
    #[must_use]
    pub const fn can_back(&self) -> bool {
        self.cursor > 0
    }

    /// Whether a forward destination is available.
    #[must_use]
    pub fn can_forward(&self) -> bool {
        self.cursor.saturating_add(1) < self.entries.len()
    }

    /// Moves backward if a previous location exists.
    pub fn back(&mut self) -> Option<&T> {
        self.cursor = self.cursor.checked_sub(1)?;
        self.current()
    }

    /// Moves forward if another location exists.
    pub fn forward(&mut self) -> Option<&T> {
        let next = self.cursor.saturating_add(1);
        self.entries.get(next)?;
        self.cursor = next;
        self.current()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn new_visit_discards_forward_branch() {
        let mut trail = LocationHistory::new("main.rs", NonZeroUsize::new(3).unwrap());
        trail.visit("lib.rs");
        trail.visit("Cargo.toml");
        assert_eq!(trail.back(), Some(&"lib.rs"));
        trail.visit("README");
        assert_eq!(trail.forward(), None);
        assert_eq!(trail.back(), Some(&"lib.rs"));
    }

    #[test]
    fn repeated_visit_does_not_evict_old_location() {
        let mut trail = LocationHistory::new(1, NonZeroUsize::new(2).unwrap());
        trail.visit(2);
        trail.visit(2);
        assert_eq!(trail.back(), Some(&1));
        assert_eq!(trail.back(), None);
        trail.forward();
        trail.visit(3);
        assert_eq!(trail.back(), Some(&2));
        assert_eq!(trail.back(), None);
    }
}
