//! Explicit admission, drain and abort transitions with correlated completion.

use std::{collections::BTreeSet, num::NonZeroUsize};

use crate::fence_counter::{Fence, FenceCounter};

/// The admission controller lifecycle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AdmissionPhase {
    /// New work may be accepted.
    Open,
    /// Admission closed; work is still outstanding.
    Draining,
    /// Admission closed and all accepted work completed.
    Drained,
    /// Outstanding work was explicitly abandoned.
    Aborted,
}

/// An admission was rejected before a ticket was issued.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AdmissionError {
    /// Admission has closed.
    Closed,
    /// Active work reached the configured bound.
    Full,
    /// No later ticket can be issued.
    Exhausted,
}

/// In-memory tracker for a bounded set of accepted work tickets.
#[derive(Debug)]
pub struct AdmissionTracker {
    phase: AdmissionPhase,
    capacity: NonZeroUsize,
    active: BTreeSet<Fence>,
    fences: FenceCounter,
}

impl AdmissionTracker {
    /// Creates an open admission tracker.
    #[must_use]
    pub fn new(capacity: NonZeroUsize) -> Self {
        Self {
            phase: AdmissionPhase::Open,
            capacity,
            active: BTreeSet::new(),
            fences: FenceCounter::default(),
        }
    }

    /// Begins one unit of work.
    ///
    /// # Errors
    /// Denies admission when closed, full, or unique tickets are exhausted.
    pub fn admit(&mut self) -> Result<Fence, AdmissionError> {
        if self.phase != AdmissionPhase::Open {
            return Err(AdmissionError::Closed);
        }
        if self.active.len() == self.capacity.get() {
            return Err(AdmissionError::Full);
        }
        let ticket = self.fences.issue().ok_or(AdmissionError::Exhausted)?;
        self.active.insert(ticket);
        Ok(ticket)
    }

    /// Closes admission, preserving every active ticket.
    pub fn drain(&mut self) {
        if self.phase == AdmissionPhase::Open {
            self.phase = if self.active.is_empty() {
                AdmissionPhase::Drained
            } else {
                AdmissionPhase::Draining
            };
        }
    }

    /// Completes an admitted ticket once, finishing a drain if appropriate.
    pub fn complete(&mut self, ticket: Fence) -> bool {
        let removed = self.active.remove(&ticket);
        if removed && self.active.is_empty() && self.phase == AdmissionPhase::Draining {
            self.phase = AdmissionPhase::Drained;
        }
        removed
    }

    /// Abandons all active tickets and returns them to the caller for cleanup.
    ///
    /// Aborting an already drained tracker preserves its drained state.
    pub fn abort(&mut self) -> BTreeSet<Fence> {
        if self.phase != AdmissionPhase::Drained {
            self.phase = AdmissionPhase::Aborted;
        }
        std::mem::take(&mut self.active)
    }

    /// Returns the current lifecycle phase.
    #[must_use]
    pub fn phase(&self) -> AdmissionPhase {
        self.phase
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn drain_rejects_new_work_and_waits_for_existing_tickets() {
        let mut tracker = AdmissionTracker::new(NonZeroUsize::new(2).expect("nonzero test input"));
        let first = tracker.admit().expect("admission is open and has capacity");
        let second = tracker.admit().expect("admission is open and has capacity");
        assert_eq!(tracker.admit(), Err(AdmissionError::Full));
        tracker.drain();
        assert_eq!(tracker.phase(), AdmissionPhase::Draining);
        assert_eq!(tracker.admit(), Err(AdmissionError::Closed));
        assert!(tracker.complete(first));
        assert!(!tracker.complete(first));
        assert!(tracker.complete(second));
        assert_eq!(tracker.phase(), AdmissionPhase::Drained);
        assert_eq!(tracker.abort(), BTreeSet::new());
        assert_eq!(tracker.phase(), AdmissionPhase::Drained);
    }

    #[test]
    fn abort_returns_active_tickets_and_invalidates_completion() {
        let mut tracker = AdmissionTracker::new(NonZeroUsize::MIN);
        let ticket = tracker.admit().expect("admission is open and has capacity");
        assert_eq!(tracker.abort(), BTreeSet::from([ticket]));
        assert!(!tracker.complete(ticket));
        tracker.drain();
        assert_eq!(tracker.phase(), AdmissionPhase::Aborted);
    }
}
