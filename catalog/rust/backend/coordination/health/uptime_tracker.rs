//! Stream up/down observations into running uptime totals and streaks.

/// Accumulates up and down durations from a stream of state observations.
///
/// Unlike computing availability after the fact from a recorded list
/// of state changes over a span, this tracker folds each observation
/// in as it arrives and answers totals, a basis-point uptime ratio
/// and the current streak at any tick, including the still-open
/// interval. Ticks come from the caller's clock and are expected to
/// be nondecreasing; an earlier tick contributes zero elapsed time
/// rather than moving the tracker backwards. Time before
/// `start_tick` counts for neither state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UptimeTracker {
    is_up: bool,
    state_since_tick: u64,
    up_ticks: u64,
    down_ticks: u64,
    transitions: usize,
}

impl UptimeTracker {
    /// Creates a tracker in the given state as of `start_tick`.
    #[must_use]
    pub const fn new(start_tick: u64, starts_up: bool) -> Self {
        Self {
            is_up: starts_up,
            state_since_tick: start_tick,
            up_ticks: 0,
            down_ticks: 0,
            transitions: 0,
        }
    }

    /// Records the observed state at `now_tick`.
    ///
    /// When the state changed, the interval that just ended is folded
    /// into the old state's total and the transition is counted. A
    /// record of the current state changes nothing: the open interval
    /// keeps running from when that state began.
    pub fn record(&mut self, is_up: bool, now_tick: u64) {
        if is_up == self.is_up {
            return;
        }
        let elapsed = now_tick.saturating_sub(self.state_since_tick);
        if self.is_up {
            self.up_ticks = self.up_ticks.saturating_add(elapsed);
        } else {
            self.down_ticks = self.down_ticks.saturating_add(elapsed);
        }
        self.is_up = is_up;
        self.state_since_tick = now_tick.max(self.state_since_tick);
        self.transitions = self.transitions.saturating_add(1);
    }

    /// Returns total up ticks, including the open interval when up.
    #[must_use]
    pub fn uptime_ticks(&self, now_tick: u64) -> u64 {
        if self.is_up {
            self.up_ticks
                .saturating_add(now_tick.saturating_sub(self.state_since_tick))
        } else {
            self.up_ticks
        }
    }

    /// Returns total down ticks, including the open interval when down.
    #[must_use]
    pub fn downtime_ticks(&self, now_tick: u64) -> u64 {
        if self.is_up {
            self.down_ticks
        } else {
            self.down_ticks
                .saturating_add(now_tick.saturating_sub(self.state_since_tick))
        }
    }

    /// Returns uptime as basis points of observed time (10000 is 100%).
    ///
    /// The ratio floors, so it never overstates availability. Returns
    /// `None` when no ticks have elapsed since the start tick.
    #[must_use]
    pub fn uptime_bp(&self, now_tick: u64) -> Option<u32> {
        let up = u128::from(self.uptime_ticks(now_tick));
        let total = up.saturating_add(u128::from(self.downtime_ticks(now_tick)));
        if total == 0 {
            return None;
        }
        let basis_points = up.saturating_mul(10_000).checked_div(total).unwrap_or(0);
        u32::try_from(basis_points).ok()
    }

    /// Returns how long the current state has held at `now_tick`.
    #[must_use]
    pub fn current_streak_ticks(&self, now_tick: u64) -> u64 {
        now_tick.saturating_sub(self.state_since_tick)
    }

    /// Returns whether the tracked service is currently up.
    #[must_use]
    pub const fn is_up(&self) -> bool {
        self.is_up
    }

    /// Returns how many state transitions have been recorded.
    #[must_use]
    pub const fn transitions(&self) -> usize {
        self.transitions
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn open_interval_counts_toward_the_current_state() {
        let tracker = UptimeTracker::new(100, true);
        assert!(tracker.is_up());
        assert_eq!(tracker.uptime_ticks(130), 30);
        assert_eq!(tracker.downtime_ticks(130), 0);
        assert_eq!(tracker.current_streak_ticks(130), 30);
        assert_eq!(tracker.transitions(), 0);
    }

    #[test]
    fn transition_folds_the_finished_interval_into_its_state() {
        let mut tracker = UptimeTracker::new(0, true);
        tracker.record(false, 40);
        assert!(!tracker.is_up());
        assert_eq!(tracker.uptime_ticks(40), 40);
        assert_eq!(tracker.downtime_ticks(40), 0);
        assert_eq!(tracker.downtime_ticks(55), 15);
        assert_eq!(tracker.current_streak_ticks(55), 15);
        tracker.record(true, 55);
        assert_eq!(tracker.uptime_ticks(55), 40);
        assert_eq!(tracker.downtime_ticks(55), 15);
        assert_eq!(tracker.uptime_ticks(60), 45);
        assert_eq!(tracker.transitions(), 2);
    }

    #[test]
    fn same_state_records_change_neither_totals_nor_streak() {
        let mut tracker = UptimeTracker::new(0, true);
        tracker.record(true, 10);
        tracker.record(true, 25);
        assert_eq!(tracker.transitions(), 0);
        assert_eq!(tracker.uptime_ticks(25), 25);
        assert_eq!(tracker.current_streak_ticks(25), 25);
        tracker.record(false, 30);
        tracker.record(false, 40);
        assert_eq!(tracker.uptime_ticks(40), 30);
        assert_eq!(tracker.downtime_ticks(40), 10);
        assert_eq!(tracker.current_streak_ticks(40), 10);
        assert_eq!(tracker.transitions(), 1);
    }

    #[test]
    fn uptime_bp_is_none_without_elapsed_time_and_floors_otherwise() {
        let mut tracker = UptimeTracker::new(10, true);
        assert_eq!(tracker.uptime_bp(10), None);
        assert_eq!(tracker.uptime_bp(11), Some(10_000));
        tracker.record(false, 11);
        // 1 up tick of 3 total: floor(10000 / 3) = 3333.
        assert_eq!(tracker.uptime_bp(13), Some(3_333));
        tracker.record(true, 13);
        // 3 up ticks of 5 total.
        assert_eq!(tracker.uptime_bp(15), Some(6_000));
    }

    #[test]
    fn starting_down_accumulates_downtime_from_the_start() {
        let mut tracker = UptimeTracker::new(50, false);
        assert!(!tracker.is_up());
        assert_eq!(tracker.downtime_ticks(70), 20);
        assert_eq!(tracker.uptime_ticks(70), 0);
        assert_eq!(tracker.uptime_bp(70), Some(0));
        tracker.record(true, 70);
        assert_eq!(tracker.uptime_bp(90), Some(5_000));
        assert_eq!(tracker.current_streak_ticks(90), 20);
    }

    #[test]
    fn earlier_ticks_never_move_the_tracker_backwards() {
        let mut tracker = UptimeTracker::new(100, true);
        tracker.record(false, 50);
        assert_eq!(tracker.uptime_ticks(100), 0);
        assert_eq!(tracker.downtime_ticks(100), 0);
        assert_eq!(tracker.uptime_bp(100), None);
        assert_eq!(tracker.current_streak_ticks(100), 0);
        assert_eq!(tracker.downtime_ticks(120), 20);
        assert_eq!(tracker.transitions(), 1);
    }

    #[test]
    fn totals_saturate_at_extreme_ticks() {
        let mut tracker = UptimeTracker::new(0, true);
        tracker.record(false, u64::MAX);
        assert_eq!(tracker.uptime_ticks(u64::MAX), u64::MAX);
        assert_eq!(tracker.uptime_bp(u64::MAX), Some(10_000));
    }
}
