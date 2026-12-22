//! Ordered startup steps that stop in reverse when one step fails.

/// One named startup step and its matching stop action.
///
/// `start` runs during [`run_startup`]; `stop` runs only for steps that
/// started successfully, in reverse order, after a later failure.
#[derive(Debug, Clone, Copy)]
pub struct StartupStep<S, E> {
    /// Stable step name used in the report.
    pub name: &'static str,
    /// Starts this step against the shared state.
    pub start: fn(&mut S) -> Result<(), E>,
    /// Stops this step during unwind; must not fail or panic.
    pub stop: fn(&mut S),
}

/// Record of one [`run_startup`] attempt.
#[derive(Debug)]
pub struct StartupReport<E> {
    started: Vec<&'static str>,
    stopped: Vec<&'static str>,
    failed_step: Option<&'static str>,
    failure: Option<E>,
}

impl<E> StartupReport<E> {
    /// Names of steps that started successfully, in start order.
    #[must_use]
    pub fn started(&self) -> &[&'static str] {
        &self.started
    }

    /// Names of steps stopped during unwind, in stop order.
    #[must_use]
    pub fn stopped(&self) -> &[&'static str] {
        &self.stopped
    }

    /// Name of the step that failed, if any.
    #[must_use]
    pub const fn failed_step(&self) -> Option<&'static str> {
        self.failed_step
    }

    /// The failure returned by the failed step, if any.
    #[must_use]
    pub const fn failure(&self) -> Option<&E> {
        self.failure.as_ref()
    }

    /// Returns whether every step started successfully.
    #[must_use]
    pub const fn is_success(&self) -> bool {
        self.failure.is_none()
    }
}

/// Starts each step in order and unwinds on the first failure.
///
/// When a step fails, every previously started step is stopped in reverse
/// order and later steps never start. An empty step list succeeds.
///
/// ```
/// use app_components::startup_sequence::{StartupStep, run_startup};
/// fn start(log: &mut Vec<&'static str>) -> Result<(), &'static str> {
///     log.push("started");
///     Ok(())
/// }
/// fn stop(log: &mut Vec<&'static str>) {
///     log.push("stopped");
/// }
/// let steps = [StartupStep { name: "only", start, stop }];
/// let mut log = Vec::new();
/// let report = run_startup(&mut log, &steps);
/// assert!(report.is_success());
/// assert_eq!(log, ["started"]);
/// ```
pub fn run_startup<S, E>(state: &mut S, steps: &[StartupStep<S, E>]) -> StartupReport<E> {
    let mut report = StartupReport {
        started: Vec::new(),
        stopped: Vec::new(),
        failed_step: None,
        failure: None,
    };
    let mut completed: Vec<&StartupStep<S, E>> = Vec::new();
    for step in steps {
        match (step.start)(state) {
            Ok(()) => {
                report.started.push(step.name);
                completed.push(step);
            }
            Err(error) => {
                report.failed_step = Some(step.name);
                report.failure = Some(error);
                for done in completed.iter().rev() {
                    (done.stop)(state);
                    report.stopped.push(done.name);
                }
                return report;
            }
        }
    }
    report
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_steps_succeed() {
        let mut log: Log = Vec::new();
        let steps: [StartupStep<Log, &'static str>; 0] = [];
        let report = run_startup(&mut log, &steps);
        assert!(report.is_success());
        assert_eq!(report.started(), [] as [&str; 0]);
        assert_eq!(report.stopped(), [] as [&str; 0]);
        assert_eq!(report.failed_step(), None);
        assert_eq!(report.failure(), None);
        assert_eq!(log, [] as [&str; 0]);
    }

    #[test]
    fn steps_start_in_order() {
        let steps = [
            StartupStep {
                name: "one",
                start: start_one,
                stop: stop_one,
            },
            StartupStep {
                name: "two",
                start: start_two,
                stop: stop_two,
            },
            StartupStep {
                name: "three",
                start: start_three,
                stop: stop_three,
            },
        ];
        let mut log: Log = Vec::new();
        let report = run_startup(&mut log, &steps);
        assert!(report.is_success());
        assert_eq!(report.started(), ["one", "two", "three"]);
        assert_eq!(report.stopped(), [] as [&str; 0]);
        assert_eq!(log, ["start one", "start two", "start three"]);
    }

    #[test]
    fn failure_at_second_step_stops_only_the_first() {
        let steps = [
            StartupStep {
                name: "one",
                start: start_one,
                stop: stop_one,
            },
            StartupStep {
                name: "two",
                start: fail_two,
                stop: stop_two,
            },
            StartupStep {
                name: "three",
                start: start_three,
                stop: stop_three,
            },
        ];
        let mut log: Log = Vec::new();
        let report = run_startup(&mut log, &steps);
        assert!(!report.is_success());
        assert_eq!(report.started(), ["one"]);
        assert_eq!(report.failed_step(), Some("two"));
        assert_eq!(report.failure(), Some(&"two unavailable"));
        assert_eq!(report.stopped(), ["one"]);
        assert_eq!(log, ["start one", "start two", "stop one"]);
    }

    #[test]
    fn failure_at_first_step_stops_nothing() {
        let steps = [
            StartupStep {
                name: "one",
                start: fail_one,
                stop: stop_one,
            },
            StartupStep {
                name: "two",
                start: start_two,
                stop: stop_two,
            },
        ];
        let mut log: Log = Vec::new();
        let report = run_startup(&mut log, &steps);
        assert!(!report.is_success());
        assert_eq!(report.started(), [] as [&str; 0]);
        assert_eq!(report.failed_step(), Some("one"));
        assert_eq!(report.stopped(), [] as [&str; 0]);
        assert_eq!(log, [] as [&str; 0]);
    }

    #[test]
    fn unwind_stops_started_steps_in_reverse_order() {
        let steps = [
            StartupStep {
                name: "one",
                start: start_one,
                stop: stop_one,
            },
            StartupStep {
                name: "two",
                start: start_two,
                stop: stop_two,
            },
            StartupStep {
                name: "three",
                start: fail_one,
                stop: stop_three,
            },
        ];
        let mut log: Log = Vec::new();
        let report = run_startup(&mut log, &steps);
        assert_eq!(report.stopped(), ["two", "one"]);
        assert_eq!(log, ["start one", "start two", "stop two", "stop one"]);
    }

    type Log = Vec<&'static str>;

    fn record_start(log: &mut Log, entry: &'static str) -> Result<(), &'static str> {
        if log.contains(&entry) {
            return Err("step started twice");
        }
        log.push(entry);
        Ok(())
    }

    fn start_one(log: &mut Log) -> Result<(), &'static str> {
        record_start(log, "start one")
    }

    fn stop_one(log: &mut Log) {
        log.push("stop one");
    }

    fn start_two(log: &mut Log) -> Result<(), &'static str> {
        record_start(log, "start two")
    }

    fn stop_two(log: &mut Log) {
        log.push("stop two");
    }

    fn fail_two(log: &mut Log) -> Result<(), &'static str> {
        log.push("start two");
        Err("two unavailable")
    }

    fn fail_one(_log: &mut Log) -> Result<(), &'static str> {
        Err("one unavailable")
    }

    fn start_three(log: &mut Log) -> Result<(), &'static str> {
        record_start(log, "start three")
    }

    fn stop_three(log: &mut Log) {
        log.push("stop three");
    }
}
