//! Start a service automatically once every dependency reports ready.

use std::{fmt, hash::Hash};

use crate::dependency_readiness::{DependencyReadiness, ReadyReport};
use crate::service_lifecycle::{IllegalTransition, ServiceLifecycle, ServiceState};

/// A lifecycle transition the gate could not make from its state.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GateError {
    /// The underlying lifecycle rejected the transition.
    IllegalTransition(IllegalTransition),
}

impl From<IllegalTransition> for GateError {
    fn from(error: IllegalTransition) -> Self {
        Self::IllegalTransition(error)
    }
}

impl fmt::Display for GateError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::IllegalTransition(error) => error.fmt(formatter),
        }
    }
}

impl std::error::Error for GateError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::IllegalTransition(error) => Some(error),
        }
    }
}

/// Outcome of reporting one dependency ready to the gate.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GateReport {
    /// The readiness effect, without a lifecycle transition.
    Ready(ReadyReport),
    /// This report completed readiness while starting, so the service
    /// transitioned to running.
    Started,
}

/// Gates the `Starting` to `Running` transition on dependency readiness.
///
/// Declare dependencies with [`StartupReadinessGate::require`], begin
/// startup, and report readiness as dependencies come up. The report that
/// completes the set while the lifecycle is `Starting` moves the service
/// to `Running` in the same call; reports made before startup begins only
/// record readiness, and the next report after `begin_start` — even an
/// `AlreadyReady` one — performs the transition then. Reporting unready
/// never stops a running service: whether un-readiness after startup
/// should stop traffic is the caller's policy, observable through
/// [`StartupReadinessGate::is_ready`].
#[derive(Debug)]
pub struct StartupReadinessGate<K: Eq + Hash + Clone> {
    readiness: DependencyReadiness<K>,
    lifecycle: ServiceLifecycle,
}

impl<K: Eq + Hash + Clone> Default for StartupReadinessGate<K> {
    fn default() -> Self {
        Self::new()
    }
}

impl<K: Eq + Hash + Clone> StartupReadinessGate<K> {
    /// Creates a gate with no required dependencies in state `New`.
    #[must_use]
    pub fn new() -> Self {
        Self {
            readiness: DependencyReadiness::new(),
            lifecycle: ServiceLifecycle::new(),
        }
    }

    /// Declares `key` as a required, initially unready dependency.
    ///
    /// Declaring while running is allowed but makes the gate unready
    /// without stopping the service, so declaring before startup is the
    /// intended order.
    ///
    /// # Errors
    /// Returns the key if it is already required.
    pub fn require(&mut self, key: K) -> Result<(), K> {
        self.readiness.require(key)
    }

    /// Moves `New` to `Starting`; readiness alone does not start yet.
    ///
    /// # Errors
    /// Returns [`GateError`] from any lifecycle state other than `New`.
    pub fn begin_start(&mut self) -> Result<ServiceState, GateError> {
        Ok(self.lifecycle.begin_start()?)
    }

    /// Marks `key` ready, starting the service if that completes the set.
    pub fn report_ready(&mut self, key: &K) -> GateReport {
        let report = self.readiness.report_ready(key);
        if self.lifecycle.state() == ServiceState::Starting && self.readiness.is_ready() {
            match self.lifecycle.start_succeeded() {
                Ok(_) => GateReport::Started,
                Err(_) => GateReport::Ready(report),
            }
        } else {
            GateReport::Ready(report)
        }
    }

    /// Marks `key` unready, returning whether it was ready.
    ///
    /// This never changes the lifecycle state, even while running.
    pub fn report_unready(&mut self, key: &K) -> bool {
        self.readiness.report_unready(key)
    }

    /// Moves `Starting` to `Failed` when startup must be abandoned.
    ///
    /// # Errors
    /// Returns [`GateError`] from any lifecycle state other than
    /// `Starting`.
    pub fn fail_start(&mut self) -> Result<ServiceState, GateError> {
        Ok(self.lifecycle.start_failed()?)
    }

    /// Returns whether at least one dependency is required and all ready.
    #[must_use]
    pub fn is_ready(&self) -> bool {
        self.readiness.is_ready()
    }

    /// Returns the keys still unready, in requirement order.
    #[must_use]
    pub fn unready(&self) -> Vec<K> {
        self.readiness.unready()
    }

    /// Returns the current lifecycle state.
    #[must_use]
    pub const fn state(&self) -> ServiceState {
        self.lifecycle.state()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn gate() -> StartupReadinessGate<&'static str> {
        let mut gate = StartupReadinessGate::new();
        gate.require("db").expect("new key");
        gate.require("cache").expect("new key");
        gate
    }

    fn running_gate() -> StartupReadinessGate<&'static str> {
        let mut gate = gate();
        gate.begin_start().expect("new can start");
        assert_eq!(
            gate.report_ready(&"db"),
            GateReport::Ready(ReadyReport::Ready)
        );
        assert_eq!(gate.report_ready(&"cache"), GateReport::Started);
        gate
    }

    #[test]
    fn last_ready_report_while_starting_starts_the_service() {
        let gate = running_gate();
        assert_eq!(gate.state(), ServiceState::Running);
        assert!(gate.is_ready());
        assert_eq!(gate.unready(), [] as [&str; 0]);
    }

    #[test]
    fn ready_reports_before_start_only_record_readiness() {
        let mut gate = gate();
        assert_eq!(
            gate.report_ready(&"db"),
            GateReport::Ready(ReadyReport::Ready)
        );
        assert_eq!(
            gate.report_ready(&"cache"),
            GateReport::Ready(ReadyReport::AllReady)
        );
        assert_eq!(gate.state(), ServiceState::New);
        assert_eq!(gate.begin_start(), Ok(ServiceState::Starting));
        // Even an already-ready re-report performs the transition now.
        assert_eq!(gate.report_ready(&"db"), GateReport::Started);
        assert_eq!(gate.state(), ServiceState::Running);
    }

    #[test]
    fn fail_start_moves_starting_to_failed() {
        let mut gate = gate();
        gate.begin_start().expect("new can start");
        assert_eq!(gate.fail_start(), Ok(ServiceState::Failed));
        assert_eq!(gate.state(), ServiceState::Failed);
    }

    #[test]
    fn illegal_transitions_return_the_wrapped_gate_error() {
        let mut gate = gate();
        let error = gate.fail_start().expect_err("new cannot fail a start");
        let GateError::IllegalTransition(inner) = error;
        assert_eq!(inner.from(), ServiceState::New);
        assert_eq!(error.to_string(), inner.to_string());
        assert_eq!(gate.state(), ServiceState::New);
        gate.begin_start().expect("new can start");
        assert!(gate.begin_start().is_err());
        assert_eq!(gate.state(), ServiceState::Starting);
    }

    #[test]
    fn reporting_unready_never_stops_a_running_service() {
        let mut gate = running_gate();
        assert!(gate.report_unready(&"db"));
        assert!(!gate.is_ready());
        assert_eq!(gate.unready(), ["db"]);
        assert_eq!(gate.state(), ServiceState::Running);
        assert!(!gate.report_unready(&"db"));
        assert!(!gate.report_unready(&"queue"));
    }

    #[test]
    fn unknown_ready_report_does_not_start_the_service() {
        let mut gate = gate();
        gate.begin_start().expect("new can start");
        assert_eq!(
            gate.report_ready(&"queue"),
            GateReport::Ready(ReadyReport::Unknown)
        );
        assert_eq!(gate.state(), ServiceState::Starting);
        assert!(!gate.is_ready());
    }

    #[test]
    fn duplicate_requirement_returns_the_key() {
        let mut gate = gate();
        assert_eq!(gate.require("db"), Err("db"));
        assert_eq!(gate.unready(), ["db", "cache"]);
        assert_eq!(
            StartupReadinessGate::<&str>::default().state(),
            ServiceState::New
        );
    }
}
