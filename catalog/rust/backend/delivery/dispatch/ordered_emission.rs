//! Bounded reordering of asynchronously completed results into issue order.

use crate::fence_counter::{Fence, FenceCounter};
use std::{collections::BTreeMap, num::NonZeroUsize};

#[derive(Debug)]
enum Slot<T> {
    Pending,
    Ready(T),
    Skipped,
}

/// One completed output or an explicitly skipped position.
#[derive(Debug, PartialEq, Eq)]
pub enum OrderedOutcome<T> {
    /// A completed result associated with its issued ticket.
    Ready(Fence, T),
    /// A cancelled, deliberately skipped ticket.
    Skipped(Fence),
}

/// A bounded reorder buffer, counting both pending and finished unconsumed slots.
#[derive(Debug)]
pub struct OrderedEmission<T> {
    slots: BTreeMap<Fence, Slot<T>>,
    limit: NonZeroUsize,
    tickets: FenceCounter,
}

impl<T> OrderedEmission<T> {
    /// Creates an empty result reorder buffer.
    #[must_use]
    pub fn new(limit: NonZeroUsize) -> Self {
        Self {
            slots: BTreeMap::new(),
            limit,
            tickets: FenceCounter::default(),
        }
    }

    /// Reserves a fresh output position if capacity and ticket space remain.
    pub fn reserve(&mut self) -> Option<Fence> {
        if self.slots.len() == self.limit.get() {
            return None;
        }
        let ticket = self.tickets.issue()?;
        self.slots.insert(ticket, Slot::Pending);
        Some(ticket)
    }

    /// Stores a result at its reserved position.
    ///
    /// # Errors
    /// Returns the value unchanged for missing, completed, or cancelled tickets.
    pub fn complete(&mut self, ticket: Fence, value: T) -> Result<(), T> {
        match self.slots.get_mut(&ticket) {
            Some(slot @ Slot::Pending) => {
                *slot = Slot::Ready(value);
                Ok(())
            }
            _ => Err(value),
        }
    }

    /// Marks an unfinished ticket skipped, unblocking emission when its turn arrives.
    pub fn cancel(&mut self, ticket: Fence) -> bool {
        match self.slots.get_mut(&ticket) {
            Some(slot @ Slot::Pending) => {
                *slot = Slot::Skipped;
                true
            }
            _ => false,
        }
    }

    /// Emits only the earliest completed or explicitly skipped position.
    pub fn pop(&mut self) -> Option<OrderedOutcome<T>> {
        let first = self.slots.first_entry()?;
        if matches!(first.get(), Slot::Pending) {
            return None;
        }
        let (ticket, slot) = first.remove_entry();
        match slot {
            Slot::Ready(value) => Some(OrderedOutcome::Ready(ticket, value)),
            Slot::Skipped => Some(OrderedOutcome::Skipped(ticket)),
            Slot::Pending => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn emits_reservations_in_order_even_when_completed_or_cancelled_out_of_order() {
        let mut emission = OrderedEmission::new(NonZeroUsize::new(2).expect("nonzero test input"));
        let first = emission
            .reserve()
            .expect("reservation capacity is available");
        let second = emission
            .reserve()
            .expect("reservation capacity is available");
        assert!(emission.reserve().is_none());
        emission
            .complete(second, "second")
            .expect("active reservation is incomplete");
        assert_eq!(emission.complete(second, "duplicate"), Err("duplicate"));
        assert_eq!(emission.pop(), None);
        assert!(emission.cancel(first));
        assert!(!emission.cancel(first));
        assert_eq!(emission.complete(first, "late"), Err("late"));
        assert_eq!(emission.pop(), Some(OrderedOutcome::Skipped(first)));
        let third = emission
            .reserve()
            .expect("reservation capacity is available");
        assert!(third > second);
        assert_eq!(
            emission.pop(),
            Some(OrderedOutcome::Ready(second, "second"))
        );
        emission
            .complete(third, "third")
            .expect("active reservation is incomplete");
        assert_eq!(emission.pop(), Some(OrderedOutcome::Ready(third, "third")));
        assert_eq!(emission.pop(), None);
    }
}
