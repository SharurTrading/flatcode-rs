//! Per-key health from heartbeats, flap detection, and the last state.

use std::collections::HashMap;
use std::hash::Hash;

use crate::flap_detector::{FlapConfigError, FlapDetector};
use crate::heartbeat_tracker::HeartbeatTracker;

/// Aggregated health of one tracked key.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Health {
    /// The key has never reported.
    Unknown,
    /// The key last reported up and is neither stale nor flapping.
    Up,
    /// The key last reported down and is neither stale nor flapping.
    Down,
    /// The key changed state too often inside the flap window.
    Flapping,
    /// The key has not reported within the staleness timeout.
    Stale,
}

/// Combines a [`HeartbeatTracker`] with one [`FlapDetector`] per key.
///
/// [`HealthAggregator::health`] applies a fixed precedence: `Unknown`
/// when the key never reported, then `Stale` when its heartbeat age
/// exceeds the stale timeout, then `Flapping` when its detector is
/// flapping, and only then `Up` or `Down` from the last reported state.
/// A stale flapping key therefore reads `Stale`, not `Flapping`.
#[derive(Debug)]
pub struct HealthAggregator<K: Eq + Hash + Clone> {
    transition_threshold: usize,
    flap_window_ticks: u64,
    stale_timeout_ticks: u64,
    heartbeats: HeartbeatTracker<K>,
    detectors: HashMap<K, FlapDetector>,
    last_is_up: HashMap<K, bool>,
}

impl<K: Eq + Hash + Clone> HealthAggregator<K> {
    /// Creates an empty aggregator with shared per-key flap settings.
    ///
    /// # Errors
    /// Returns the [`FlapConfigError`] if the transition threshold or
    /// the flap window is zero. A zero stale timeout is allowed and
    /// makes any key stale once its heartbeat age is positive.
    pub fn new(
        transition_threshold: usize,
        flap_window_ticks: u64,
        stale_timeout_ticks: u64,
    ) -> Result<Self, FlapConfigError> {
        FlapDetector::new(transition_threshold, flap_window_ticks)?;
        Ok(Self {
            transition_threshold,
            flap_window_ticks,
            stale_timeout_ticks,
            heartbeats: HeartbeatTracker::new(),
            detectors: HashMap::new(),
            last_is_up: HashMap::new(),
        })
    }

    /// Records one state report: a heartbeat, a flap observation, and
    /// the key's last reported state. A first report creates the key's
    /// flap detector and counts no transition.
    pub fn report(&mut self, key: K, is_up: bool, now_tick: u64) {
        self.heartbeats.beat(key.clone(), now_tick);
        if !self.detectors.contains_key(&key) {
            // Configuration was validated at construction, so this cannot fail.
            if let Ok(detector) =
                FlapDetector::new(self.transition_threshold, self.flap_window_ticks)
            {
                self.detectors.insert(key.clone(), detector);
            }
        }
        if let Some(detector) = self.detectors.get_mut(&key) {
            detector.record(is_up, now_tick);
        }
        self.last_is_up.insert(key, is_up);
    }

    /// Returns the key's health at `now_tick` in precedence order:
    /// unknown, stale, flapping, then the last reported up/down state.
    ///
    /// Querying evicts expired flap transitions for the key.
    pub fn health(&mut self, key: &K, now_tick: u64) -> Health {
        let Some(age_ticks) = self.heartbeats.age_ticks(key, now_tick) else {
            return Health::Unknown;
        };
        if age_ticks > self.stale_timeout_ticks {
            return Health::Stale;
        }
        if self
            .detectors
            .get_mut(key)
            .is_some_and(|detector| detector.is_flapping(now_tick))
        {
            return Health::Flapping;
        }
        match self.last_is_up.get(key) {
            Some(true) => Health::Up,
            Some(false) => Health::Down,
            None => Health::Unknown,
        }
    }

    /// Forgets a key's heartbeat, flap history, and last state.
    ///
    /// Returns whether the key was tracked.
    pub fn remove(&mut self, key: &K) -> bool {
        let was_tracked = self.heartbeats.remove(key).is_some();
        self.detectors.remove(key);
        self.last_is_up.remove(key);
        was_tracked
    }

    /// Returns how many keys have reported and not been removed.
    #[must_use]
    pub fn tracked_count(&self) -> usize {
        self.heartbeats.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn aggregator() -> HealthAggregator<&'static str> {
        HealthAggregator::new(3, 20, 10).expect("valid flap configuration")
    }

    #[test]
    fn rejects_invalid_flap_configuration() {
        assert!(matches!(
            HealthAggregator::<&str>::new(0, 20, 10),
            Err(FlapConfigError::ZeroThreshold)
        ));
        assert!(matches!(
            HealthAggregator::<&str>::new(3, 0, 10),
            Err(FlapConfigError::ZeroWindow)
        ));
        assert!(HealthAggregator::<&str>::new(3, 20, 0).is_ok());
    }

    #[test]
    fn never_reported_key_is_unknown() {
        let mut health = aggregator();
        assert_eq!(health.tracked_count(), 0);
        assert_eq!(health.health(&"missing", 0), Health::Unknown);
        assert!(!health.remove(&"missing"));
    }

    #[test]
    fn last_reported_state_decides_up_and_down() {
        let mut health = aggregator();
        health.report("a", true, 0);
        health.report("b", false, 0);
        assert_eq!(health.tracked_count(), 2);
        assert_eq!(health.health(&"a", 1), Health::Up);
        assert_eq!(health.health(&"b", 1), Health::Down);
        health.report("b", true, 2);
        assert_eq!(health.health(&"b", 3), Health::Up);
    }

    #[test]
    fn rapid_transitions_report_flapping_until_they_age_out() {
        let mut health = aggregator();
        health.report("a", true, 0);
        health.report("a", false, 1);
        health.report("a", true, 2);
        assert_eq!(health.health(&"a", 2), Health::Up);
        health.report("a", false, 3);
        assert_eq!(health.health(&"a", 3), Health::Flapping);
        health.report("a", false, 13);
        assert_eq!(health.health(&"a", 13), Health::Flapping);
        health.report("a", false, 23);
        assert_eq!(health.health(&"a", 23), Health::Down);
    }

    #[test]
    fn staleness_beats_flapping_in_precedence() {
        let mut health = aggregator();
        health.report("a", true, 0);
        health.report("a", false, 1);
        health.report("a", true, 2);
        health.report("a", false, 3);
        assert_eq!(health.health(&"a", 3), Health::Flapping);
        // No report after tick 3: at tick 14 the age is 11, past the timeout.
        assert_eq!(health.health(&"a", 14), Health::Stale);
    }

    #[test]
    fn heartbeat_age_exactly_at_the_timeout_is_not_stale() {
        let mut health = aggregator();
        health.report("a", true, 5);
        assert_eq!(health.health(&"a", 15), Health::Up);
        assert_eq!(health.health(&"a", 16), Health::Stale);
        health.report("a", true, 16);
        assert_eq!(health.health(&"a", 16), Health::Up);
    }

    #[test]
    fn remove_forgets_the_heartbeat_flap_history_and_state() {
        let mut health = aggregator();
        health.report("a", true, 0);
        health.report("a", false, 1);
        health.report("a", true, 2);
        health.report("a", false, 3);
        health.report("b", true, 3);
        assert!(health.remove(&"a"));
        assert_eq!(health.tracked_count(), 1);
        assert_eq!(health.health(&"a", 3), Health::Unknown);
        health.report("a", false, 4);
        // A fresh detector counts no transition for the first report.
        assert_eq!(health.health(&"a", 4), Health::Down);
        assert_eq!(health.health(&"b", 4), Health::Up);
    }
}
