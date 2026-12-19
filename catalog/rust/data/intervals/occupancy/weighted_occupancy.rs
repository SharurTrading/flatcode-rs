//! Capacity checks and peak usage for intervals that consume different quantities.

use std::ops::Range;

/// Usage and capacity constraints within one nonempty window.
#[derive(Debug, PartialEq, Eq)]
pub struct WeightedOccupancy {
    /// Largest simultaneous quantity.
    pub peak: u64,
    /// Earliest tick at the peak, or the window start for an idle window.
    pub first_peak: u64,
    /// Maximal spans where the requested additional quantity would not fit.
    pub blocked: Vec<Range<u64>>,
}

/// Invalid bounds or usage beyond the available supply.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CapacityError {
    /// The observation window is empty or reversed.
    InvalidWindow,
    /// Index of the first interval with reversed endpoints.
    Reversed(usize),
    /// First tick at which total usage exceeds capacity.
    Exceeded(u64),
}

// At a shared endpoint, release units before checking new allocations.
#[derive(PartialEq, Eq, PartialOrd, Ord)]
enum Change {
    Release(u64),
    Acquire(u64),
}

/// Check the entire timeline, reporting usage only within the half-open window.
///
/// Empty intervals and zero quantities have no effect. Zero demand never blocks,
/// and demand above capacity blocks the entire window. Inputs may be unordered.
///
/// # Errors
/// Rejects invalid window bounds, then reversed intervals in input order, then
/// the earliest overload anywhere, including totals beyond the integer range.
///
/// # Panics
/// Only if a release has no matching earlier allocation, which the construction
/// of paired events for nonempty intervals prevents.
pub fn weighted_occupancy(
    bookings: impl IntoIterator<Item = (Range<u64>, u64)>,
    window: Range<u64>,
    capacity: u64,
    demand: u64,
) -> Result<WeightedOccupancy, CapacityError> {
    if window.is_empty() {
        return Err(CapacityError::InvalidWindow);
    }
    let mut events = Vec::new();
    for (index, (span, units)) in bookings.into_iter().enumerate() {
        if span.start > span.end {
            return Err(CapacityError::Reversed(index));
        }
        if !span.is_empty() && units != 0 {
            events.push((span.start, Change::Acquire(units)));
            events.push((span.end, Change::Release(units)));
        }
    }
    events.sort_unstable();

    let mut usage = WeightedOccupancy {
        peak: 0,
        first_peak: window.start,
        blocked: Vec::new(),
    };
    let mut active = 0_u64;
    let mut start = window.start;
    for (tick, change) in events {
        let end = tick.clamp(window.start, window.end);
        if start < end {
            usage.record(start..end, active, capacity, demand);
            start = end;
        }
        active = match change {
            Change::Release(units) => active.checked_sub(units).expect("matching allocation"),
            Change::Acquire(units) => active
                .checked_add(units)
                .filter(|&total| total <= capacity)
                .ok_or(CapacityError::Exceeded(tick))?,
        };
    }
    if start < window.end {
        usage.record(start..window.end, active, capacity, demand);
    }
    Ok(usage)
}

impl WeightedOccupancy {
    fn record(&mut self, span: Range<u64>, active: u64, capacity: u64, demand: u64) {
        if active > self.peak {
            self.peak = active;
            self.first_peak = span.start;
        }
        if demand > capacity.saturating_sub(active) {
            match self.blocked.last_mut() {
                Some(last) if last.end == span.start => last.end = span.end,
                _ => self.blocked.push(span),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_first_peak_is_clipped_and_adjacent_shortfalls_merge() {
        let bookings = [(6..12, 5), (1..4, 5), (4..6, 4)];
        let usage = weighted_occupancy(bookings, 3..9, 6, 3).unwrap();
        assert_eq!((usage.peak, usage.first_peak), (5, 3));
        assert_eq!(usage.blocked, vec![std::ops::Range { start: 3, end: 9 }]);
    }

    #[test]
    fn an_exact_fit_after_release_is_available_even_at_the_tick_limit() {
        let bookings = [(4..u64::MAX, 3), (0..4, u64::MAX)];
        let usage = weighted_occupancy(bookings, 4..u64::MAX, u64::MAX, u64::MAX - 3).unwrap();
        assert_eq!((usage.peak, usage.first_peak), (3, 4));
        assert_eq!(usage.blocked, Vec::<Range<u64>>::new());
    }

    #[test]
    fn zero_demand_still_detects_the_first_overload_outside_the_window() {
        let bookings = [(8..10, 1), (2..4, 1), (1..10, u64::MAX)];
        assert_eq!(
            weighted_occupancy(bookings, 5..6, u64::MAX, 0),
            Err(CapacityError::Exceeded(2))
        );
    }

    #[test]
    fn excess_demand_blocks_even_an_idle_window() {
        let usage = weighted_occupancy([(2..2, 8), (1..7, 0)], 1..7, 3, 4).unwrap();
        assert_eq!((usage.peak, usage.first_peak), (0, 1));
        assert_eq!(usage.blocked, vec![std::ops::Range { start: 1, end: 7 }]);
    }

    #[test]
    fn window_and_original_interval_errors_precede_overload() {
        let end = 3;
        let bookings = [(0..1, 9), (5..end, 0)];
        assert_eq!(
            weighted_occupancy(bookings.clone(), 1..1, 1, 0),
            Err(CapacityError::InvalidWindow)
        );
        assert_eq!(
            weighted_occupancy(bookings, 0..1, 1, 0),
            Err(CapacityError::Reversed(1))
        );
    }
}
