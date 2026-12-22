//! A guarded service lifecycle state machine with an entered-state history.

use std::fmt;

/// One state of a service's lifecycle.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ServiceState {
    /// Created but not yet started; also the state a reset returns to.
    New,
    /// Startup has begun and has neither succeeded nor failed yet.
    Starting,
    /// Startup succeeded; the service is serving.
    Running,
    /// Shutdown has begun and has not finished yet.
    Stopping,
    /// Shutdown finished cleanly. Terminal until reset.
    Stopped,
    /// Startup failed, or the service failed while running or stopping.
    /// Terminal until reset.
    Failed,
}

impl fmt::Display for ServiceState {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::New => "new",
            Self::Starting => "starting",
            Self::Running => "running",
            Self::Stopping => "stopping",
            Self::Stopped => "stopped",
            Self::Failed => "failed",
        })
    }
}

/// A lifecycle transition was attempted from a state that forbids it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IllegalTransition {
    from: ServiceState,
    attempted: &'static str,
}

impl IllegalTransition {
    /// Returns the state the lifecycle was in (and remains in).
    #[must_use]
    pub const fn from(&self) -> ServiceState {
        self.from
    }

    /// Returns the name of the transition that was attempted.
    #[must_use]
    pub const fn attempted(&self) -> &'static str {
        self.attempted
    }
}

impl fmt::Display for IllegalTransition {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "cannot {} from {} state",
            self.attempted, self.from
        )
    }
}

impl std::error::Error for IllegalTransition {}

/// Tracks one service through start, run, stop, failure, and reset.
///
/// Each method makes exactly the transition its name states, or fails
/// with [`IllegalTransition`] and changes nothing. Every state entered
/// is appended to an unbounded history that starts with the initial
/// `New`; a service's lifecycle crosses few states, so the history stays
/// small and needs no cap. Resetting a terminal service records a fresh
/// `New` in the same history rather than clearing it.
#[derive(Debug)]
pub struct ServiceLifecycle {
    state: ServiceState,
    history: Vec<ServiceState>,
}

impl ServiceLifecycle {
    /// Creates a lifecycle in [`ServiceState::New`].
    #[must_use]
    pub fn new() -> Self {
        Self {
            state: ServiceState::New,
            history: vec![ServiceState::New],
        }
    }

    /// Moves `New` to `Starting`.
    ///
    /// # Errors
    /// Returns [`IllegalTransition`] from any other state.
    pub fn begin_start(&mut self) -> Result<ServiceState, IllegalTransition> {
        self.transition("begin_start", &[ServiceState::New], ServiceState::Starting)
    }

    /// Moves `Starting` to `Running`.
    ///
    /// # Errors
    /// Returns [`IllegalTransition`] from any other state.
    pub fn start_succeeded(&mut self) -> Result<ServiceState, IllegalTransition> {
        self.transition(
            "start_succeeded",
            &[ServiceState::Starting],
            ServiceState::Running,
        )
    }

    /// Moves `Starting` to `Failed`.
    ///
    /// # Errors
    /// Returns [`IllegalTransition`] from any other state.
    pub fn start_failed(&mut self) -> Result<ServiceState, IllegalTransition> {
        self.transition(
            "start_failed",
            &[ServiceState::Starting],
            ServiceState::Failed,
        )
    }

    /// Moves `Running` to `Stopping`.
    ///
    /// # Errors
    /// Returns [`IllegalTransition`] from any other state.
    pub fn begin_stop(&mut self) -> Result<ServiceState, IllegalTransition> {
        self.transition(
            "begin_stop",
            &[ServiceState::Running],
            ServiceState::Stopping,
        )
    }

    /// Moves `Stopping` to `Stopped`.
    ///
    /// # Errors
    /// Returns [`IllegalTransition`] from any other state.
    pub fn stop_succeeded(&mut self) -> Result<ServiceState, IllegalTransition> {
        self.transition(
            "stop_succeeded",
            &[ServiceState::Stopping],
            ServiceState::Stopped,
        )
    }

    /// Moves `Running` or `Stopping` to `Failed`.
    ///
    /// # Errors
    /// Returns [`IllegalTransition`] from any other state.
    pub fn fail(&mut self) -> Result<ServiceState, IllegalTransition> {
        self.transition(
            "fail",
            &[ServiceState::Running, ServiceState::Stopping],
            ServiceState::Failed,
        )
    }

    /// Moves `Stopped` or `Failed` back to `New`.
    ///
    /// # Errors
    /// Returns [`IllegalTransition`] from any other state.
    pub fn reset(&mut self) -> Result<ServiceState, IllegalTransition> {
        self.transition(
            "reset",
            &[ServiceState::Stopped, ServiceState::Failed],
            ServiceState::New,
        )
    }

    /// Returns the current state.
    #[must_use]
    pub const fn state(&self) -> ServiceState {
        self.state
    }

    /// Returns whether the service is in [`ServiceState::Running`].
    #[must_use]
    pub const fn is_running(&self) -> bool {
        matches!(self.state, ServiceState::Running)
    }

    /// Returns whether the service is `Stopped` or `Failed`, the two
    /// states that only a reset can leave.
    #[must_use]
    pub const fn is_terminal(&self) -> bool {
        matches!(self.state, ServiceState::Stopped | ServiceState::Failed)
    }

    /// Returns every state entered in order, starting with the initial
    /// `New`. Failed transitions add nothing.
    #[must_use]
    pub fn history(&self) -> &[ServiceState] {
        &self.history
    }

    fn transition(
        &mut self,
        attempted: &'static str,
        allowed_from: &[ServiceState],
        target: ServiceState,
    ) -> Result<ServiceState, IllegalTransition> {
        if !allowed_from.contains(&self.state) {
            return Err(IllegalTransition {
                from: self.state,
                attempted,
            });
        }
        self.state = target;
        self.history.push(target);
        Ok(target)
    }
}

impl Default for ServiceLifecycle {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn running() -> ServiceLifecycle {
        let mut lifecycle = ServiceLifecycle::new();
        lifecycle.begin_start().expect("new can start");
        lifecycle.start_succeeded().expect("starting can run");
        lifecycle
    }

    #[test]
    fn full_happy_path_records_every_state_entered() {
        let mut lifecycle = ServiceLifecycle::new();
        assert_eq!(lifecycle.state(), ServiceState::New);
        assert!(!lifecycle.is_running());
        assert!(!lifecycle.is_terminal());
        assert_eq!(lifecycle.history(), [ServiceState::New]);
        assert_eq!(lifecycle.begin_start(), Ok(ServiceState::Starting));
        assert_eq!(lifecycle.start_succeeded(), Ok(ServiceState::Running));
        assert!(lifecycle.is_running());
        assert_eq!(lifecycle.begin_stop(), Ok(ServiceState::Stopping));
        assert!(!lifecycle.is_running());
        assert_eq!(lifecycle.stop_succeeded(), Ok(ServiceState::Stopped));
        assert!(lifecycle.is_terminal());
        assert_eq!(
            lifecycle.history(),
            [
                ServiceState::New,
                ServiceState::Starting,
                ServiceState::Running,
                ServiceState::Stopping,
                ServiceState::Stopped
            ]
        );
        assert_eq!(ServiceLifecycle::default().state(), ServiceState::New);
    }

    #[test]
    fn illegal_transition_reports_from_and_attempted_and_changes_nothing() {
        let mut lifecycle = ServiceLifecycle::new();
        let error = lifecycle
            .start_succeeded()
            .expect_err("new cannot skip starting");
        assert_eq!(error.from(), ServiceState::New);
        assert_eq!(error.attempted(), "start_succeeded");
        assert_eq!(error.to_string(), "cannot start_succeeded from new state");
        assert_eq!(lifecycle.state(), ServiceState::New);
        assert_eq!(lifecycle.history(), [ServiceState::New]);
        assert!(lifecycle.begin_stop().is_err());
        assert!(lifecycle.stop_succeeded().is_err());
        assert!(lifecycle.fail().is_err());
        assert!(lifecycle.reset().is_err());
        assert_eq!(lifecycle.history(), [ServiceState::New]);
    }

    #[test]
    fn failed_start_is_terminal_and_can_reset_to_new() {
        let mut lifecycle = ServiceLifecycle::new();
        lifecycle.begin_start().expect("new can start");
        assert_eq!(lifecycle.start_failed(), Ok(ServiceState::Failed));
        assert!(lifecycle.is_terminal());
        assert!(!lifecycle.is_running());
        assert!(lifecycle.begin_start().is_err());
        assert_eq!(lifecycle.reset(), Ok(ServiceState::New));
        assert!(!lifecycle.is_terminal());
        assert_eq!(
            lifecycle.history(),
            [
                ServiceState::New,
                ServiceState::Starting,
                ServiceState::Failed,
                ServiceState::New
            ]
        );
        // A reset service can live a whole second life.
        assert_eq!(lifecycle.begin_start(), Ok(ServiceState::Starting));
        assert_eq!(lifecycle.start_succeeded(), Ok(ServiceState::Running));
    }

    #[test]
    fn fail_moves_running_and_stopping_to_failed_only() {
        let mut from_running = running();
        assert_eq!(from_running.fail(), Ok(ServiceState::Failed));
        assert!(from_running.is_terminal());
        let error = from_running.fail().expect_err("failed cannot fail again");
        assert_eq!(error.from(), ServiceState::Failed);
        assert_eq!(error.attempted(), "fail");

        let mut from_stopping = running();
        from_stopping.begin_stop().expect("running can stop");
        assert_eq!(from_stopping.fail(), Ok(ServiceState::Failed));
        assert_eq!(
            from_stopping.history(),
            [
                ServiceState::New,
                ServiceState::Starting,
                ServiceState::Running,
                ServiceState::Stopping,
                ServiceState::Failed
            ]
        );
    }

    #[test]
    fn stopped_service_resets_but_cannot_restart_or_fail() {
        let mut lifecycle = running();
        lifecycle.begin_stop().expect("running can stop");
        lifecycle.stop_succeeded().expect("stopping can finish");
        assert!(lifecycle.begin_start().is_err());
        assert!(lifecycle.fail().is_err());
        assert!(lifecycle.begin_stop().is_err());
        assert_eq!(lifecycle.state(), ServiceState::Stopped);
        assert_eq!(lifecycle.reset(), Ok(ServiceState::New));
        assert_eq!(lifecycle.state(), ServiceState::New);
    }

    #[test]
    fn reset_is_illegal_before_a_terminal_state() {
        let mut lifecycle = ServiceLifecycle::new();
        let error = lifecycle.reset().expect_err("new has nothing to reset");
        assert_eq!(error.attempted(), "reset");
        lifecycle.begin_start().expect("new can start");
        assert!(lifecycle.reset().is_err());
        lifecycle.start_succeeded().expect("starting can run");
        assert!(lifecycle.is_running());
        let error = lifecycle.reset().expect_err("running must stop first");
        assert_eq!(error.from(), ServiceState::Running);
        lifecycle.begin_stop().expect("running can stop");
        assert!(lifecycle.reset().is_err());
        assert_eq!(lifecycle.state(), ServiceState::Stopping);
    }

    #[test]
    fn each_transition_is_only_legal_from_its_own_state() {
        let mut lifecycle = running();
        // From Running only begin_stop and fail are legal.
        assert!(lifecycle.begin_start().is_err());
        assert!(lifecycle.start_succeeded().is_err());
        assert!(lifecycle.start_failed().is_err());
        assert!(lifecycle.stop_succeeded().is_err());
        assert_eq!(lifecycle.state(), ServiceState::Running);
        assert_eq!(
            lifecycle.history(),
            [
                ServiceState::New,
                ServiceState::Starting,
                ServiceState::Running
            ]
        );
    }
}
