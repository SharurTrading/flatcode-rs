//! A test clock that only moves when the test advances it.

use std::fmt;

/// A requested tick would move the clock backward.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClockMovedBackward {
    /// The clock's current tick, left unchanged.
    pub current_tick: u64,
    /// The rejected tick behind the current tick.
    pub requested_tick: u64,
}

impl ClockMovedBackward {
    /// Return the clock's current tick, left unchanged.
    #[must_use]
    pub const fn current_tick(self) -> u64 {
        self.current_tick
    }

    /// Return the rejected tick behind the current tick.
    #[must_use]
    pub const fn requested_tick(self) -> u64 {
        self.requested_tick
    }
}

impl fmt::Display for ClockMovedBackward {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "clock cannot move backward from {} to {}",
            self.current_tick, self.requested_tick
        )
    }
}

impl std::error::Error for ClockMovedBackward {}

/// A monotonic tick source controlled directly by the test.
///
/// Reading the clock never advances it, so repeated reads are stable
/// until the test moves time forward.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ManualClock {
    current_tick: u64,
}

impl ManualClock {
    /// Create a clock stopped at `start_tick`.
    #[must_use]
    pub const fn new(start_tick: u64) -> Self {
        Self {
            current_tick: start_tick,
        }
    }

    /// Return the current tick without advancing the clock.
    #[must_use]
    pub const fn now_tick(self) -> u64 {
        self.current_tick
    }

    /// Move the clock forward by `delta_ticks`, saturating at `u64::MAX`.
    ///
    /// Returns the new current tick.
    pub fn advance(&mut self, delta_ticks: u64) -> u64 {
        self.current_tick = self.current_tick.saturating_add(delta_ticks);
        self.current_tick
    }

    /// Move the clock to `tick`.
    ///
    /// # Errors
    /// Returns `ClockMovedBackward`, leaving the clock unchanged, if
    /// `tick` is behind the current tick. Setting the current tick is
    /// allowed.
    pub fn set(&mut self, tick: u64) -> Result<(), ClockMovedBackward> {
        if tick < self.current_tick {
            return Err(ClockMovedBackward {
                current_tick: self.current_tick,
                requested_tick: tick,
            });
        }
        self.current_tick = tick;
        Ok(())
    }

    /// Move the clock forward to `tick` and return the new current tick.
    ///
    /// # Errors
    /// Returns `ClockMovedBackward`, leaving the clock unchanged, if
    /// `tick` is behind the current tick.
    pub fn advance_to(&mut self, tick: u64) -> Result<u64, ClockMovedBackward> {
        self.set(tick)?;
        Ok(self.current_tick)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repeated_reads_are_stable_until_advanced() {
        let mut clock = ManualClock::new(10);
        assert_eq!(clock.now_tick(), 10);
        assert_eq!(clock.now_tick(), 10);
        assert_eq!(clock.advance(0), 10);
        assert_eq!(clock.now_tick(), 10);
    }

    #[test]
    fn advance_accumulates_and_returns_new_now() {
        let mut clock = ManualClock::new(3);
        assert_eq!(clock.advance(4), 7);
        assert_eq!(clock.advance(5), 12);
        assert_eq!(clock.now_tick(), 12);
    }

    #[test]
    fn advance_saturates_at_max_tick() {
        let mut clock = ManualClock::new(u64::MAX.saturating_sub(1));
        assert_eq!(clock.advance(10), u64::MAX);
        assert_eq!(clock.advance(10), u64::MAX);
        assert_eq!(clock.now_tick(), u64::MAX);
    }

    #[test]
    fn set_forward_and_to_equal_tick_are_allowed() {
        let mut clock = ManualClock::new(10);
        clock.set(10).expect("equal tick is allowed");
        assert_eq!(clock.now_tick(), 10);
        clock.set(25).expect("forward tick is allowed");
        assert_eq!(clock.now_tick(), 25);
    }

    #[test]
    fn set_backward_is_rejected_and_leaves_state_unchanged() {
        let mut clock = ManualClock::new(10);
        let error = clock.set(9).expect_err("backward tick is rejected");
        assert_eq!(
            error,
            ClockMovedBackward {
                current_tick: 10,
                requested_tick: 9,
            }
        );
        assert_eq!(clock.now_tick(), 10);
    }

    #[test]
    fn advance_to_returns_new_now_and_rejects_backward() {
        let mut clock = ManualClock::new(0);
        assert_eq!(clock.advance_to(42).expect("advance to 42"), 42);
        assert_eq!(clock.advance_to(42).expect("equal tick is allowed"), 42);
        let error = clock.advance_to(41).expect_err("backward tick is rejected");
        assert_eq!(error.current_tick(), 42);
        assert_eq!(error.requested_tick(), 41);
        assert_eq!(clock.now_tick(), 42);
    }

    #[test]
    fn clock_starting_at_zero_stays_until_advanced() {
        let mut clock = ManualClock::new(0);
        assert_eq!(clock.now_tick(), 0);
        assert_eq!(clock.advance(1), 1);
        assert_eq!(clock.now_tick(), 1);
    }
}
