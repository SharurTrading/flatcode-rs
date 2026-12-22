//! Roll per-dependency health up by criticality into one verdict.

use std::collections::HashMap;
use std::hash::Hash;

use crate::flap_detector::FlapConfigError;
use crate::health_aggregator::{Health, HealthAggregator};

/// Combined health of every registered dependency.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RollupHealth {
    /// Nothing is registered, or no registered dependency has reported.
    Unknown,
    /// Every registered dependency reports [`Health::Up`].
    Up,
    /// No critical dependency is bad, but something registered is not up.
    Degraded,
    /// A critical dependency is down, flapping, or stale.
    Down,
}

/// Wraps a [`HealthAggregator`] with a critical/optional registry.
///
/// Only registered keys may report; reports for other keys are refused so
/// stray heartbeats cannot invent dependencies. The rollup at one tick
/// reads: [`RollupHealth::Unknown`] when nothing is registered or every
/// registered key is still [`Health::Unknown`];
/// [`RollupHealth::Down`] when any critical key is down, flapping, or
/// stale; otherwise [`RollupHealth::Degraded`] when any registered key is
/// not up, including an optional bad key or a not-yet-reported critical
/// key beside a known one; and [`RollupHealth::Up`] only when every
/// registered key is up.
///
/// ```
/// use app_components::dependency_health_rollup::{DependencyHealthRollup, RollupHealth};
/// let mut rollup = DependencyHealthRollup::new(3, 20, 10)?;
/// rollup.register("db", true)?;
/// rollup.register("cache", false)?;
/// assert!(rollup.report("db", true, 0));
/// assert!(rollup.report("cache", false, 0));
/// assert_eq!(rollup.overall(1), RollupHealth::Degraded);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug)]
pub struct DependencyHealthRollup<K: Eq + Hash + Clone> {
    aggregator: HealthAggregator<K>,
    critical: HashMap<K, bool>,
}

impl<K: Eq + Hash + Clone> DependencyHealthRollup<K> {
    /// Creates an empty rollup with the aggregator's flap and stale settings.
    ///
    /// # Errors
    /// Returns the [`FlapConfigError`] when the transition threshold or
    /// flap window is zero, exactly as [`HealthAggregator::new`].
    pub fn new(
        transition_threshold: usize,
        flap_window_ticks: u64,
        stale_timeout_ticks: u64,
    ) -> Result<Self, FlapConfigError> {
        Ok(Self {
            aggregator: HealthAggregator::new(
                transition_threshold,
                flap_window_ticks,
                stale_timeout_ticks,
            )?,
            critical: HashMap::new(),
        })
    }

    /// Registers one dependency as critical or optional.
    ///
    /// # Errors
    /// Returns the key unchanged when it is already registered.
    pub fn register(&mut self, key: K, critical: bool) -> Result<(), K> {
        if self.critical.contains_key(&key) {
            return Err(key);
        }
        self.critical.insert(key, critical);
        Ok(())
    }

    /// Records one state report for a registered key.
    ///
    /// Returns false, recording nothing, for an unregistered key.
    pub fn report(&mut self, key: K, is_up: bool, now_tick: u64) -> bool {
        if !self.critical.contains_key(&key) {
            return false;
        }
        self.aggregator.report(key, is_up, now_tick);
        true
    }

    /// Returns one key's aggregated health at `now_tick`.
    ///
    /// Unregistered and never-reported keys both read [`Health::Unknown`].
    pub fn health_of(&mut self, key: &K, now_tick: u64) -> Health {
        self.aggregator.health(key, now_tick)
    }

    /// Returns the combined verdict over every registered key at `now_tick`.
    pub fn overall(&mut self, now_tick: u64) -> RollupHealth {
        if self.critical.is_empty() {
            return RollupHealth::Unknown;
        }
        let registry: Vec<(K, bool)> = self
            .critical
            .iter()
            .map(|(key, critical)| (key.clone(), *critical))
            .collect();
        let mut any_known = false;
        let mut any_not_up = false;
        for (key, is_critical) in &registry {
            let health = self.aggregator.health(key, now_tick);
            if health != Health::Unknown {
                any_known = true;
            }
            if *is_critical && matches!(health, Health::Down | Health::Flapping | Health::Stale) {
                return RollupHealth::Down;
            }
            if health != Health::Up {
                any_not_up = true;
            }
        }
        if !any_known {
            return RollupHealth::Unknown;
        }
        if any_not_up {
            return RollupHealth::Degraded;
        }
        RollupHealth::Up
    }

    /// Returns how many dependencies are registered.
    #[must_use]
    pub fn registered_count(&self) -> usize {
        self.critical.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unregistered_and_unreported_rollups_are_unknown() {
        let mut rollup = rollup();
        assert_eq!(rollup.overall(0), RollupHealth::Unknown);
        assert_eq!(rollup.register("db", true), Ok(()));
        assert_eq!(rollup.overall(0), RollupHealth::Unknown);
        assert_eq!(rollup.register("db", false), Err("db"));
        assert_eq!(rollup.registered_count(), 1);
        assert_eq!(rollup.health_of(&"db", 0), Health::Unknown);
    }

    fn rollup() -> DependencyHealthRollup<&'static str> {
        DependencyHealthRollup::new(3, 20, 10).expect("valid flap configuration")
    }

    #[test]
    fn invalid_flap_configuration_is_rejected() {
        assert!(matches!(
            DependencyHealthRollup::<&str>::new(0, 20, 10),
            Err(FlapConfigError::ZeroThreshold)
        ));
        assert!(matches!(
            DependencyHealthRollup::<&str>::new(3, 0, 10),
            Err(FlapConfigError::ZeroWindow)
        ));
    }

    #[test]
    fn reports_for_unregistered_keys_are_refused() {
        let mut rollup = rollup();
        assert!(!rollup.report("ghost", true, 0));
        assert_eq!(rollup.register("db", true), Ok(()));
        assert!(rollup.report("db", true, 0));
        assert_eq!(rollup.health_of(&"ghost", 0), Health::Unknown);
        assert_eq!(rollup.overall(1), RollupHealth::Up);
    }

    #[test]
    fn critical_down_flapping_and_stale_each_read_down() {
        let mut rollup = rollup();
        assert_eq!(rollup.register("db", true), Ok(()));
        assert_eq!(rollup.register("cache", false), Ok(()));
        assert!(rollup.report("cache", true, 0));
        assert!(rollup.report("db", false, 0));
        assert_eq!(rollup.overall(1), RollupHealth::Down);
        assert!(rollup.report("db", true, 1));
        assert!(rollup.report("cache", true, 1));
        assert_eq!(rollup.overall(1), RollupHealth::Up);
        // No db report after tick 1: stale past the 10-tick timeout.
        assert!(rollup.report("cache", true, 12));
        assert_eq!(rollup.health_of(&"db", 12), Health::Stale);
        assert_eq!(rollup.overall(12), RollupHealth::Down);
    }

    #[test]
    fn optional_bad_or_critical_unknown_degrades_beside_a_known_good() {
        let mut rollup = rollup();
        assert_eq!(rollup.register("db", true), Ok(()));
        assert_eq!(rollup.register("cache", false), Ok(()));
        assert_eq!(rollup.register("queue", true), Ok(()));
        assert!(rollup.report("db", true, 0));
        assert!(rollup.report("cache", false, 0));
        // queue (critical) has not reported yet; cache is down.
        assert_eq!(rollup.overall(1), RollupHealth::Degraded);
        assert!(rollup.report("cache", true, 1));
        // Only the unknown critical queue keeps this from reading Up.
        assert_eq!(rollup.overall(1), RollupHealth::Degraded);
        assert!(rollup.report("queue", true, 1));
        assert_eq!(rollup.overall(1), RollupHealth::Up);
    }

    #[test]
    fn critical_flapping_reads_down_until_transitions_age_out() {
        let mut rollup = rollup();
        assert_eq!(rollup.register("db", true), Ok(()));
        for (tick, is_up) in [(0, true), (1, false), (2, true), (3, false)] {
            assert!(rollup.report("db", is_up, tick));
        }
        assert_eq!(rollup.health_of(&"db", 3), Health::Flapping);
        assert_eq!(rollup.overall(3), RollupHealth::Down);
        assert!(rollup.report("db", false, 13));
        assert!(rollup.report("db", false, 23));
        assert_eq!(rollup.health_of(&"db", 23), Health::Down);
        assert_eq!(rollup.overall(23), RollupHealth::Down);
        assert!(rollup.report("db", true, 24));
        assert_eq!(rollup.overall(24), RollupHealth::Up);
    }
}
