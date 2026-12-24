//! Shared availability for pools with different capacities and usage.

use crate::{
    grid_availability::grid_availability, merge_ranges::InvalidRange,
    weighted_occupancy::weighted_occupancy,
};
use std::{num::NonZeroU64, ops::Range};

pub use crate::{grid_availability::GridAvailability, weighted_occupancy::CapacityError};

/// Peak load for one pool before the prospective booking.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Peak {
    /// Maximum simultaneous units within the window.
    pub units: u64,
    /// First tick at that load, or the window start when idle.
    pub at: u64,
}

/// Collect constraints one pool at a time, without retaining the caller's records.
#[derive(Debug)]
pub struct CapacityCalendar {
    window: Range<u64>,
    blocked: Vec<Range<u64>>,
}

impl CapacityCalendar {
    /// Start with the whole half-open window available.
    ///
    /// # Errors
    /// Returns [`CapacityError::InvalidWindow`] for empty or reversed bounds.
    pub fn new(window: Range<u64>) -> Result<Self, CapacityError> {
        if window.is_empty() {
            return Err(CapacityError::InvalidWindow);
        }
        Ok(Self {
            window,
            blocked: Vec::new(),
        })
    }

    /// Include a pool and return its peak. Use zero demand to inspect it without
    /// limiting shared availability. An error leaves the calendar unchanged.
    ///
    /// # Errors
    /// Reports the first reversed booking by index, then the earliest overload
    /// on the entire timeline, including times outside the window.
    pub fn include(
        &mut self,
        capacity: u64,
        demand: u64,
        bookings: impl IntoIterator<Item = (Range<u64>, u64)>,
    ) -> Result<Peak, CapacityError> {
        let usage = weighted_occupancy(bookings, self.window.clone(), capacity, demand)?;
        self.blocked.extend(usage.blocked);
        Ok(Peak {
            units: usage.peak,
            at: usage.first_peak,
        })
    }

    /// Return all shared gaps and at most `limit` alternative bookings.
    /// Candidate starts are multiples of `step` from zero.
    ///
    /// # Errors
    /// Returns [`InvalidRange`] for a reversed range. The calendar stores only valid ones.
    pub fn openings(
        &self,
        duration: NonZeroU64,
        step: NonZeroU64,
        limit: usize,
    ) -> Result<GridAvailability, InvalidRange> {
        grid_availability(&self.blocked, self.window.clone(), duration, step, limit)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_booking_must_fit_every_pool_on_the_same_grid() {
        let mut calendar = CapacityCalendar::new(0..20).unwrap();
        let machines = calendar.include(4, 3, [(5..8, 2), (6..10, 1)]).unwrap();
        assert_eq!(machines, Peak { units: 3, at: 6 });
        calendar.include(2, 1, [(1..3, 1), (12..14, 2)]).unwrap();
        let duration = NonZeroU64::new(3).unwrap();
        let step = NonZeroU64::new(2).unwrap();
        let options = calendar.openings(duration, step, 4).unwrap();
        assert_eq!(options.gaps, [0..5, 8..12, 14..20]);
        assert_eq!(options.slots, [0..3, 2..5, 8..11, 14..17]);
    }

    #[test]
    fn rejected_pool_leaves_previous_constraints_intact() {
        let mut calendar = CapacityCalendar::new(1..8).unwrap();
        calendar.include(2, 1, [(3..5, 2)]).unwrap();
        let tick = NonZeroU64::MIN;
        let before = calendar.openings(tick, tick, 3).unwrap();
        let rejected = calendar.include(1, 1, [(1..2, 1), (9..11, 1), (10..12, 1)]);
        assert_eq!(rejected, Err(CapacityError::Exceeded(10)));
        assert_eq!(calendar.openings(tick, tick, 3).unwrap(), before);
    }

    #[test]
    fn an_empty_window_is_rejected_before_any_pool_is_added() {
        assert!(matches!(
            CapacityCalendar::new(3..3),
            Err(CapacityError::InvalidWindow)
        ));
    }
}
