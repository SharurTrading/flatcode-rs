//! Bounded restart decisions with a failure window and stability reset.

use std::fmt;

/// Invalid restart policy configuration.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InvalidRestartPolicy {
    /// The policy must allow at least one restart.
    ZeroMaxRestarts,
    /// The failure window must span at least one tick.
    ZeroWindowTicks,
}

impl fmt::Display for InvalidRestartPolicy {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ZeroMaxRestarts => formatter.write_str("max restarts must be positive"),
            Self::ZeroWindowTicks => formatter.write_str("window ticks must be positive"),
        }
    }
}

impl std::error::Error for InvalidRestartPolicy {}

/// Decision taken when a failure is recorded.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RestartDecision {
    /// Restart is allowed; the number counts this restart within the window.
    Restart {
        /// 1-based restart number after recording this failure.
        restart_number: usize,
    },
    /// The failure window holds more failures than the policy allows.
    GiveUp,
}

/// Decides restarts from recent failure ticks supplied by the caller.
///
/// Callers record each (re)start with `record_started`. When a failure
/// follows a run of at least `stable_ticks`, earlier failures are
/// forgotten first; with `stable_ticks` of 0, any recorded start makes
/// the next failure clear the history.
#[derive(Debug)]
pub struct RestartPolicy {
    max_restarts: usize,
    window_ticks: u64,
    stable_ticks: u64,
    failures: Vec<u64>,
    last_started: Option<u64>,
}

impl RestartPolicy {
    /// Creates a policy allowing `max_restarts` restarts per window.
    ///
    /// # Errors
    /// Returns an error if `max_restarts` or `window_ticks` is zero.
    /// `stable_ticks` may be zero.
    pub fn new(
        max_restarts: usize,
        window_ticks: u64,
        stable_ticks: u64,
    ) -> Result<Self, InvalidRestartPolicy> {
        if max_restarts == 0 {
            return Err(InvalidRestartPolicy::ZeroMaxRestarts);
        }
        if window_ticks == 0 {
            return Err(InvalidRestartPolicy::ZeroWindowTicks);
        }
        Ok(Self {
            max_restarts,
            window_ticks,
            stable_ticks,
            failures: Vec::new(),
            last_started: None,
        })
    }

    /// Records that the supervised work started at `now_tick`.
    pub fn record_started(&mut self, now_tick: u64) {
        self.last_started = Some(now_tick);
    }

    /// Records a failure at `now_tick` and decides whether to restart.
    ///
    /// A preceding run of at least `stable_ticks` clears the failure
    /// history first. Failures at least `window_ticks` old at `now_tick`
    /// are evicted before this failure is counted.
    pub fn record_failure(&mut self, now_tick: u64) -> RestartDecision {
        let ran_stably = self
            .last_started
            .is_some_and(|started| now_tick.saturating_sub(started) >= self.stable_ticks);
        if ran_stably {
            self.failures.clear();
        }
        self.evict_expired(now_tick);
        self.failures.push(now_tick);
        let failure_count = self.failures.len();
        if failure_count <= self.max_restarts {
            RestartDecision::Restart {
                restart_number: failure_count,
            }
        } else {
            RestartDecision::GiveUp
        }
    }

    /// Returns failures still inside the window at `now_tick`, evicting old ones.
    #[must_use]
    pub fn failure_count(&mut self, now_tick: u64) -> usize {
        self.evict_expired(now_tick);
        self.failures.len()
    }

    /// Forgets every recorded failure and start.
    pub fn reset(&mut self) {
        self.failures.clear();
        self.last_started = None;
    }

    fn evict_expired(&mut self, now_tick: u64) {
        let window_ticks = self.window_ticks;
        self.failures
            .retain(|&tick| now_tick.saturating_sub(tick) < window_ticks);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_zero_max_restarts_and_zero_window() {
        assert!(matches!(
            RestartPolicy::new(0, 100, 10),
            Err(InvalidRestartPolicy::ZeroMaxRestarts)
        ));
        assert!(matches!(
            RestartPolicy::new(2, 0, 10),
            Err(InvalidRestartPolicy::ZeroWindowTicks)
        ));
        assert!(RestartPolicy::new(2, 100, 0).is_ok());
    }

    #[test]
    fn restarts_up_to_the_maximum_then_gives_up() {
        let mut policy = RestartPolicy::new(2, 100, 10).expect("valid policy");
        assert_eq!(
            policy.record_failure(0),
            RestartDecision::Restart { restart_number: 1 }
        );
        assert_eq!(
            policy.record_failure(1),
            RestartDecision::Restart { restart_number: 2 }
        );
        assert_eq!(policy.record_failure(2), RestartDecision::GiveUp);
        assert_eq!(policy.failure_count(2), 3);
    }

    #[test]
    fn failures_older_than_the_window_stop_counting() {
        let mut policy = RestartPolicy::new(2, 10, 1_000).expect("valid policy");
        assert_eq!(
            policy.record_failure(0),
            RestartDecision::Restart { restart_number: 1 }
        );
        assert_eq!(
            policy.record_failure(5),
            RestartDecision::Restart { restart_number: 2 }
        );
        assert_eq!(
            policy.record_failure(11),
            RestartDecision::Restart { restart_number: 2 }
        );
        assert_eq!(policy.failure_count(11), 2);
    }

    #[test]
    fn failure_exactly_at_window_cutoff_is_evicted() {
        let mut policy = RestartPolicy::new(3, 10, 1_000).expect("valid policy");
        assert_eq!(
            policy.record_failure(5),
            RestartDecision::Restart { restart_number: 1 }
        );
        assert_eq!(policy.failure_count(14), 1);
        assert_eq!(policy.failure_count(15), 0);
    }

    #[test]
    fn stable_run_clears_history_before_counting() {
        let mut policy = RestartPolicy::new(2, 1_000, 20).expect("valid policy");
        assert_eq!(
            policy.record_failure(0),
            RestartDecision::Restart { restart_number: 1 }
        );
        assert_eq!(
            policy.record_failure(1),
            RestartDecision::Restart { restart_number: 2 }
        );
        policy.record_started(2);
        assert_eq!(
            policy.record_failure(22),
            RestartDecision::Restart { restart_number: 1 }
        );
        assert_eq!(policy.failure_count(22), 1);
    }

    #[test]
    fn short_run_does_not_clear_history() {
        let mut policy = RestartPolicy::new(2, 1_000, 20).expect("valid policy");
        assert_eq!(
            policy.record_failure(0),
            RestartDecision::Restart { restart_number: 1 }
        );
        assert_eq!(
            policy.record_failure(1),
            RestartDecision::Restart { restart_number: 2 }
        );
        policy.record_started(2);
        assert_eq!(policy.record_failure(21), RestartDecision::GiveUp);
        assert_eq!(policy.failure_count(21), 3);
    }

    #[test]
    fn zero_stable_ticks_counts_any_recorded_run_as_stable() {
        let mut policy = RestartPolicy::new(1, 1_000, 0).expect("valid policy");
        assert_eq!(
            policy.record_failure(0),
            RestartDecision::Restart { restart_number: 1 }
        );
        policy.record_started(5);
        assert_eq!(
            policy.record_failure(5),
            RestartDecision::Restart { restart_number: 1 }
        );
    }

    #[test]
    fn reset_forgets_failures_and_start() {
        let mut policy = RestartPolicy::new(1, 1_000, 10).expect("valid policy");
        assert_eq!(
            policy.record_failure(0),
            RestartDecision::Restart { restart_number: 1 }
        );
        policy.record_started(1);
        policy.reset();
        assert_eq!(policy.failure_count(50), 0);
        assert_eq!(
            policy.record_failure(50),
            RestartDecision::Restart { restart_number: 1 }
        );
    }
}
