//! Graceful drain coordination for in-flight work permits.

use std::collections::HashSet;
use std::fmt;

/// Lifecycle state of a drain coordinator.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DrainState {
    /// New work may enter.
    Accepting,
    /// No new work; in-flight work may still finish.
    Draining,
    /// Drained and closed; no work may enter or remain.
    Closed,
}

/// A coordinator could not be closed yet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CloseError {
    /// Draining has not begun, or the coordinator is already closed.
    NotDraining,
    /// Work is still in flight.
    StillInFlight {
        /// Number of permits still outstanding.
        count: usize,
    },
}

impl fmt::Display for CloseError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotDraining => formatter.write_str("drain has not begun"),
            Self::StillInFlight { .. } => formatter.write_str("work is still in flight"),
        }
    }
}

impl std::error::Error for CloseError {}

/// Copyable token for one unit of in-flight work, identified by a unique id.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct DrainPermit {
    id: u64,
}

impl DrainPermit {
    /// Returns this permit's unique id.
    #[must_use]
    pub const fn id(self) -> u64 {
        self.id
    }
}

/// Admits work while accepting, then drains and closes once it all exits.
#[derive(Debug)]
pub struct DrainCoordinator {
    state: DrainState,
    permit_ids: HashSet<u64>,
    next_permit_id: Option<u64>,
}

impl DrainCoordinator {
    /// Creates a coordinator in the accepting state.
    #[must_use]
    pub fn new() -> Self {
        Self {
            state: DrainState::Accepting,
            permit_ids: HashSet::new(),
            next_permit_id: Some(1),
        }
    }

    /// Admits one unit of work while accepting, returning its permit.
    ///
    /// Returns `None` once draining or closed, or if permit ids run out.
    pub fn try_enter(&mut self) -> Option<DrainPermit> {
        if self.state != DrainState::Accepting {
            return None;
        }
        let id = self.next_permit_id?;
        self.next_permit_id = id.checked_add(1);
        self.permit_ids.insert(id);
        Some(DrainPermit { id })
    }

    /// Marks a permit finished; false for unknown or already-exited permits.
    pub fn exit(&mut self, permit: DrainPermit) -> bool {
        self.permit_ids.remove(&permit.id)
    }

    /// Stops admitting new work; false if already draining or closed.
    pub fn begin_drain(&mut self) -> bool {
        if self.state != DrainState::Accepting {
            return false;
        }
        self.state = DrainState::Draining;
        true
    }

    /// Returns whether draining has begun and no work remains in flight.
    #[must_use]
    pub fn is_drained(&self) -> bool {
        self.state == DrainState::Draining && self.permit_ids.is_empty()
    }

    /// Closes a fully drained coordinator.
    ///
    /// # Errors
    /// Returns an error without changing state if draining has not begun
    /// or work is still in flight.
    pub fn close(&mut self) -> Result<(), CloseError> {
        if self.state != DrainState::Draining {
            return Err(CloseError::NotDraining);
        }
        if !self.permit_ids.is_empty() {
            return Err(CloseError::StillInFlight {
                count: self.permit_ids.len(),
            });
        }
        self.state = DrainState::Closed;
        Ok(())
    }

    /// Returns the number of permits still in flight.
    #[must_use]
    pub fn in_flight(&self) -> usize {
        self.permit_ids.len()
    }

    /// Returns the current lifecycle state.
    #[must_use]
    pub const fn state(&self) -> DrainState {
        self.state
    }
}

impl Default for DrainCoordinator {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepting_coordinator_admits_unique_permits() {
        let mut coordinator = DrainCoordinator::new();
        let first = coordinator.try_enter().expect("accepting");
        let second = coordinator.try_enter().expect("accepting");
        assert_ne!(first.id(), second.id());
        assert_eq!(coordinator.in_flight(), 2);
        assert_eq!(coordinator.state(), DrainState::Accepting);
    }

    #[test]
    fn drain_blocks_new_work_but_lets_in_flight_finish() {
        let mut coordinator = DrainCoordinator::new();
        let permit = coordinator.try_enter().expect("accepting");
        assert!(coordinator.begin_drain());
        assert_eq!(coordinator.try_enter(), None);
        assert!(!coordinator.is_drained());
        assert!(coordinator.exit(permit));
        assert!(coordinator.is_drained());
    }

    #[test]
    fn begin_drain_twice_returns_false() {
        let mut coordinator = DrainCoordinator::new();
        assert!(coordinator.begin_drain());
        assert!(!coordinator.begin_drain());
        assert_eq!(coordinator.state(), DrainState::Draining);
    }

    #[test]
    fn duplicate_or_unknown_exit_returns_false() {
        let mut coordinator = DrainCoordinator::new();
        let permit = coordinator.try_enter().expect("accepting");
        assert!(coordinator.exit(permit));
        assert!(!coordinator.exit(permit));
        assert!(!coordinator.exit(DrainPermit { id: 999 }));
        assert_eq!(coordinator.in_flight(), 0);
    }

    #[test]
    fn close_requires_draining_and_no_in_flight_work() {
        let mut coordinator = DrainCoordinator::new();
        let permit = coordinator.try_enter().expect("accepting");
        assert_eq!(coordinator.close(), Err(CloseError::NotDraining));
        assert!(coordinator.begin_drain());
        assert_eq!(
            coordinator.close(),
            Err(CloseError::StillInFlight { count: 1 })
        );
        assert_eq!(coordinator.state(), DrainState::Draining);
        assert!(coordinator.exit(permit));
        assert_eq!(coordinator.close(), Ok(()));
        assert_eq!(coordinator.state(), DrainState::Closed);
    }

    #[test]
    fn closed_coordinator_admits_nothing_and_cannot_redrain() {
        let mut coordinator = DrainCoordinator::new();
        assert!(coordinator.begin_drain());
        assert!(coordinator.is_drained());
        assert_eq!(coordinator.close(), Ok(()));
        assert_eq!(coordinator.try_enter(), None);
        assert!(!coordinator.begin_drain());
        assert_eq!(coordinator.close(), Err(CloseError::NotDraining));
    }
}
