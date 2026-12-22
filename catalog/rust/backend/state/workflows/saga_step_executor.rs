//! Execute saga steps in order and compensate completed steps on failure.

use crate::compensating_workflow::CompensatingWorkflow;

/// One named saga step with its forward action and its compensation.
#[derive(Debug, Clone, Copy)]
pub struct SagaStep<S, E> {
    /// Step name recorded in the [`SagaReport`].
    pub name: &'static str,
    /// Forward action; only run while every earlier step succeeded.
    pub run: fn(&mut S) -> Result<(), E>,
    /// Undo for a completed forward action; run during rollback.
    pub compensate: fn(&mut S) -> Result<(), E>,
}

/// What one [`execute_saga`] run did, including its rollback.
#[derive(Debug, PartialEq, Eq)]
pub struct SagaReport<E> {
    completed: Vec<&'static str>,
    failed_step: Option<&'static str>,
    failure: Option<E>,
    compensated: Vec<&'static str>,
    compensation_failures: Vec<(&'static str, E)>,
}

impl<E> SagaReport<E> {
    /// Returns the steps whose forward action succeeded, in run order.
    #[must_use]
    pub fn completed(&self) -> &[&'static str] {
        &self.completed
    }

    /// Returns the step whose forward action failed, if any.
    #[must_use]
    pub fn failed_step(&self) -> Option<&'static str> {
        self.failed_step
    }

    /// Borrows the forward failure, if any.
    #[must_use]
    pub fn failure(&self) -> Option<&E> {
        self.failure.as_ref()
    }

    /// Returns the steps successfully compensated, in compensation order.
    #[must_use]
    pub fn compensated(&self) -> &[&'static str] {
        &self.compensated
    }

    /// Returns each compensation that failed, in compensation order.
    #[must_use]
    pub fn compensation_failures(&self) -> &[(&'static str, E)] {
        &self.compensation_failures
    }

    /// Reports whether every step's forward action succeeded.
    #[must_use]
    pub fn is_success(&self) -> bool {
        self.failed_step.is_none()
    }
}

/// Runs `steps` in order against `state`, compensating on the first failure.
///
/// After each successful step its compensation is recorded in a
/// [`CompensatingWorkflow`] keyed by step index. On failure the workflow is
/// failed and compensations run in reverse completion order. A failing
/// compensation is recorded and acknowledged to the workflow so earlier
/// compensations still run; it is not retried, and the report's
/// `compensation_failures` is the record that it remains undone.
pub fn execute_saga<S, E>(state: &mut S, steps: &[SagaStep<S, E>]) -> SagaReport<E> {
    let mut workflow: CompensatingWorkflow<usize, usize> = CompensatingWorkflow::new();
    let mut report = SagaReport {
        completed: Vec::new(),
        failed_step: None,
        failure: None,
        compensated: Vec::new(),
        compensation_failures: Vec::new(),
    };
    for (index, step) in steps.iter().enumerate() {
        match (step.run)(state) {
            Ok(()) => {
                report.completed.push(step.name);
                // Unique index keys before any failure always record.
                let _recorded = workflow.completed(index, index);
            }
            Err(error) => {
                report.failed_step = Some(step.name);
                report.failure = Some(error);
                workflow.fail();
                break;
            }
        }
    }
    while let Some((&index, _)) = workflow.next_compensation() {
        let step = &steps[index];
        match (step.compensate)(state) {
            Ok(()) => report.compensated.push(step.name),
            Err(error) => report.compensation_failures.push((step.name, error)),
        }
        // Acknowledged either way so earlier compensations still run.
        let _acknowledged = workflow.compensate(&index);
    }
    report
}

#[cfg(test)]
mod tests {
    use super::*;

    type Log = Vec<&'static str>;
    type Step = SagaStep<Log, &'static str>;

    fn record(log: &mut Log, action: &'static str) -> Result<(), &'static str> {
        if log.contains(&action) {
            return Err("action recorded twice");
        }
        log.push(action);
        Ok(())
    }
    fn run_a(log: &mut Log) -> Result<(), &'static str> {
        record(log, "run a")
    }
    fn run_b(log: &mut Log) -> Result<(), &'static str> {
        record(log, "run b")
    }
    fn run_c_fails(log: &mut Log) -> Result<(), &'static str> {
        log.push("run c");
        Err("c broke")
    }
    fn undo_a(log: &mut Log) -> Result<(), &'static str> {
        record(log, "undo a")
    }
    fn undo_b(log: &mut Log) -> Result<(), &'static str> {
        record(log, "undo b")
    }
    fn undo_b_fails(log: &mut Log) -> Result<(), &'static str> {
        log.push("undo b");
        Err("undo b broke")
    }
    fn undo_never(log: &mut Log) -> Result<(), &'static str> {
        record(log, "undo never")
    }

    const A: Step = SagaStep {
        name: "a",
        run: run_a,
        compensate: undo_a,
    };
    const B: Step = SagaStep {
        name: "b",
        run: run_b,
        compensate: undo_b,
    };
    const C_FAILING: Step = SagaStep {
        name: "c",
        run: run_c_fails,
        compensate: undo_never,
    };

    #[test]
    fn all_steps_succeed_without_compensation() {
        let mut log = Log::new();
        let report = execute_saga(&mut log, &[A, B]);
        assert!(report.is_success());
        assert_eq!(report.completed(), ["a", "b"]);
        assert_eq!(report.failed_step(), None);
        assert_eq!(report.failure(), None);
        assert_eq!(report.compensated(), [] as [&str; 0]);
        assert_eq!(report.compensation_failures(), []);
        assert_eq!(log, ["run a", "run b"]);
    }

    #[test]
    fn empty_saga_succeeds() {
        let mut log = Log::new();
        let report = execute_saga(&mut log, &[] as &[Step]);
        assert!(report.is_success());
        assert_eq!(report.completed(), [] as [&str; 0]);
        assert_eq!(log, [] as [&str; 0]);
    }

    #[test]
    fn third_step_failure_compensates_in_reverse_order() {
        let mut log = Log::new();
        let report = execute_saga(&mut log, &[A, B, C_FAILING]);
        assert!(!report.is_success());
        assert_eq!(report.completed(), ["a", "b"]);
        assert_eq!(report.failed_step(), Some("c"));
        assert_eq!(report.failure(), Some(&"c broke"));
        assert_eq!(report.compensated(), ["b", "a"]);
        assert_eq!(report.compensation_failures(), []);
        assert_eq!(log, ["run a", "run b", "run c", "undo b", "undo a"]);
    }

    #[test]
    fn first_step_failure_compensates_nothing() {
        let mut log = Log::new();
        let report = execute_saga(&mut log, &[C_FAILING, A]);
        assert!(!report.is_success());
        assert_eq!(report.completed(), [] as [&str; 0]);
        assert_eq!(report.failed_step(), Some("c"));
        assert_eq!(report.compensated(), [] as [&str; 0]);
        assert_eq!(log, ["run c"]);
    }

    #[test]
    fn failing_compensation_is_recorded_and_earlier_ones_still_run() {
        let b_bad_undo = SagaStep {
            name: "b",
            run: run_b,
            compensate: undo_b_fails,
        };
        let mut log = Log::new();
        let report = execute_saga(&mut log, &[A, b_bad_undo, C_FAILING]);
        assert!(!report.is_success());
        assert_eq!(report.compensated(), ["a"]);
        assert_eq!(report.compensation_failures(), [("b", "undo b broke")]);
        assert_eq!(log, ["run a", "run b", "run c", "undo b", "undo a"]);
    }

    #[test]
    fn failed_step_is_not_compensated() {
        let mut log = Log::new();
        let report = execute_saga(&mut log, &[A, C_FAILING]);
        assert_eq!(report.compensated(), ["a"]);
        assert!(!log.contains(&"undo never"));
    }
}
