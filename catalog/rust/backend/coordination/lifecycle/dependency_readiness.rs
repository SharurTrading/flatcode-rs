//! Track named dependencies until every required one reports ready.

use std::hash::Hash;

/// Outcome of reporting one dependency ready.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReadyReport {
    /// The key is not a required dependency.
    Unknown,
    /// The dependency was already reported ready.
    AlreadyReady,
    /// The dependency became ready; others are still outstanding.
    Ready,
    /// This report made every required dependency ready.
    AllReady,
}

/// Readiness of a caller-defined set of dependencies.
///
/// Requirements are declared with [`DependencyReadiness::require`];
/// dependencies then report ready or unready by key. An empty requirement
/// set is never ready, so readiness cannot be claimed before anything was
/// declared.
///
/// ```
/// use app_components::dependency_readiness::{DependencyReadiness, ReadyReport};
/// let mut readiness: DependencyReadiness<&str> = DependencyReadiness::default();
/// readiness.require("db")?;
/// readiness.require("cache")?;
/// assert_eq!(readiness.report_ready(&"db"), ReadyReport::Ready);
/// assert_eq!(readiness.report_ready(&"cache"), ReadyReport::AllReady);
/// assert!(readiness.is_ready());
/// # Ok::<(), &'static str>(())
/// ```
#[derive(Debug)]
pub struct DependencyReadiness<K: Eq + Hash + Clone> {
    dependencies: Vec<(K, bool)>,
}

impl<K: Eq + Hash + Clone> Default for DependencyReadiness<K> {
    fn default() -> Self {
        Self::new()
    }
}

impl<K: Eq + Hash + Clone> DependencyReadiness<K> {
    /// Creates a tracker with no required dependencies.
    #[must_use]
    pub fn new() -> Self {
        Self {
            dependencies: Vec::new(),
        }
    }

    /// Declares `key` as a required, initially unready dependency.
    ///
    /// # Errors
    /// Returns the key if it is already required.
    pub fn require(&mut self, key: K) -> Result<(), K> {
        if self
            .dependencies
            .iter()
            .any(|(existing, _)| existing == &key)
        {
            return Err(key);
        }
        self.dependencies.push((key, false));
        Ok(())
    }

    /// Marks `key` ready and reports the effect on the whole set.
    pub fn report_ready(&mut self, key: &K) -> ReadyReport {
        let Some((_, ready)) = self
            .dependencies
            .iter_mut()
            .find(|(existing, _)| existing == key)
        else {
            return ReadyReport::Unknown;
        };
        if *ready {
            return ReadyReport::AlreadyReady;
        }
        *ready = true;
        if self.is_ready() {
            ReadyReport::AllReady
        } else {
            ReadyReport::Ready
        }
    }

    /// Marks `key` unready, returning whether it was ready.
    pub fn report_unready(&mut self, key: &K) -> bool {
        let Some((_, ready)) = self
            .dependencies
            .iter_mut()
            .find(|(existing, _)| existing == key)
        else {
            return false;
        };
        let was_ready = *ready;
        *ready = false;
        was_ready
    }

    /// Returns whether at least one dependency is required and all are ready.
    #[must_use]
    pub fn is_ready(&self) -> bool {
        !self.dependencies.is_empty() && self.dependencies.iter().all(|(_, ready)| *ready)
    }

    /// Returns the keys still unready, in requirement order.
    #[must_use]
    pub fn unready(&self) -> Vec<K> {
        self.dependencies
            .iter()
            .filter(|(_, ready)| !*ready)
            .map(|(key, _)| key.clone())
            .collect()
    }

    /// Returns the number of ready dependencies.
    #[must_use]
    pub fn ready_count(&self) -> usize {
        self.dependencies.iter().filter(|(_, ready)| *ready).count()
    }

    /// Returns the number of required dependencies.
    #[must_use]
    pub fn required_count(&self) -> usize {
        self.dependencies.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tracker() -> DependencyReadiness<&'static str> {
        let mut readiness = DependencyReadiness::new();
        readiness.require("db").expect("new key");
        readiness.require("cache").expect("new key");
        readiness
    }

    #[test]
    fn empty_tracker_is_never_ready() {
        let readiness: DependencyReadiness<&str> = DependencyReadiness::new();
        assert!(!readiness.is_ready());
        assert_eq!(readiness.required_count(), 0);
        assert_eq!(readiness.ready_count(), 0);
        assert_eq!(readiness.unready(), [] as [&str; 0]);
    }

    #[test]
    fn duplicate_requirement_returns_the_key() {
        let mut readiness = tracker();
        assert_eq!(readiness.require("db"), Err("db"));
        assert_eq!(readiness.required_count(), 2);
    }

    #[test]
    fn readiness_completes_only_with_the_last_report() {
        let mut readiness = tracker();
        assert!(!readiness.is_ready());
        assert_eq!(readiness.report_ready(&"db"), ReadyReport::Ready);
        assert!(!readiness.is_ready());
        assert_eq!(readiness.unready(), ["cache"]);
        assert_eq!(readiness.report_ready(&"cache"), ReadyReport::AllReady);
        assert!(readiness.is_ready());
        assert_eq!(readiness.ready_count(), 2);
        assert_eq!(readiness.unready(), [] as [&str; 0]);
    }

    #[test]
    fn unknown_and_repeated_reports_are_distinguished() {
        let mut readiness = tracker();
        assert_eq!(readiness.report_ready(&"queue"), ReadyReport::Unknown);
        assert_eq!(readiness.report_ready(&"db"), ReadyReport::Ready);
        assert_eq!(readiness.report_ready(&"db"), ReadyReport::AlreadyReady);
        assert_eq!(readiness.ready_count(), 1);
    }

    #[test]
    fn reporting_unready_reopens_the_gate() {
        let mut readiness = tracker();
        assert_eq!(readiness.report_ready(&"db"), ReadyReport::Ready);
        assert_eq!(readiness.report_ready(&"cache"), ReadyReport::AllReady);
        assert!(readiness.report_unready(&"db"));
        assert!(!readiness.is_ready());
        assert!(!readiness.report_unready(&"db"));
        assert!(!readiness.report_unready(&"queue"));
        assert_eq!(readiness.unready(), ["db"]);
        assert_eq!(readiness.report_ready(&"db"), ReadyReport::AllReady);
    }

    #[test]
    fn unready_lists_keys_in_requirement_order() {
        let mut readiness = tracker();
        readiness.require("queue").expect("new key");
        assert_eq!(readiness.report_ready(&"cache"), ReadyReport::Ready);
        assert_eq!(readiness.unready(), ["db", "queue"]);
    }
}
