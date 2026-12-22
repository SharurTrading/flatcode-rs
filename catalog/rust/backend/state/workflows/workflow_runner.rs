//! Run a caller-defined state machine to a terminal state, a step limit, or a failure.

/// Outcome of one [`run_workflow`] call.
///
/// `steps` always counts the step calls that returned a next state;
/// a failed step call is not counted.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WorkflowOutcome<St, E> {
    /// A terminal state was reached, possibly the initial state.
    Finished {
        /// The terminal state the run stopped in.
        state: St,
        /// How many successful step calls the run took.
        steps: usize,
    },
    /// The step limit was reached in a non-terminal state.
    StepLimitReached {
        /// The state the run stopped in.
        state: St,
        /// How many successful step calls the run took.
        steps: usize,
    },
    /// A step call failed.
    Failed {
        /// The state the failing step was entered from.
        state: St,
        /// How many successful step calls preceded the failure.
        steps: usize,
        /// The error the failing step returned.
        error: E,
    },
}

/// Drives `step` from `initial` until a terminal state, `max_steps`, or an error.
///
/// The terminal check runs before every step call, so an initial state
/// listed in `terminal` finishes with zero steps and `step` never runs,
/// and a run that reaches a terminal state exactly at `max_steps` still
/// finishes. A `max_steps` of zero with a non-terminal initial state
/// reaches the limit with zero steps. Edge legality between states is
/// the step function's own business: unlike a declared transition
/// table, this runner only bounds how long the caller-defined machine
/// runs and reports where it stopped. The context `state` is passed to
/// every step call for the caller to read and update.
pub fn run_workflow<S, St, E>(
    state: &mut S,
    initial: St,
    terminal: &[St],
    max_steps: usize,
    step: &mut impl FnMut(&mut S, &St) -> Result<St, E>,
) -> WorkflowOutcome<St, E>
where
    St: Clone + PartialEq,
{
    let mut current = initial;
    let mut steps: usize = 0;
    loop {
        if terminal.contains(&current) {
            return WorkflowOutcome::Finished {
                state: current,
                steps,
            };
        }
        if steps == max_steps {
            return WorkflowOutcome::StepLimitReached {
                state: current,
                steps,
            };
        }
        match step(state, &current) {
            Ok(next) => {
                current = next;
                steps = steps.saturating_add(1);
            }
            Err(error) => {
                return WorkflowOutcome::Failed {
                    state: current,
                    steps,
                    error,
                };
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    enum Phase {
        Draft,
        Review,
        Done,
    }

    #[test]
    fn three_state_machine_runs_to_its_terminal_state() {
        let mut log: Vec<Phase> = Vec::new();
        let outcome = run_workflow(
            &mut log,
            Phase::Draft,
            &[Phase::Done],
            10,
            &mut |log: &mut Vec<Phase>, phase: &Phase| {
                log.push(*phase);
                Ok::<Phase, ()>(match phase {
                    Phase::Draft => Phase::Review,
                    Phase::Review | Phase::Done => Phase::Done,
                })
            },
        );
        assert_eq!(
            outcome,
            WorkflowOutcome::Finished {
                state: Phase::Done,
                steps: 2
            }
        );
        assert_eq!(log, [Phase::Draft, Phase::Review]);
    }

    #[test]
    fn immediate_terminal_state_finishes_without_running_a_step() {
        let mut calls = 0_usize;
        let outcome = run_workflow(
            &mut calls,
            Phase::Done,
            &[Phase::Done],
            10,
            &mut |calls: &mut usize, _phase: &Phase| {
                *calls = calls.saturating_add(1);
                Ok::<Phase, ()>(Phase::Draft)
            },
        );
        assert_eq!(
            outcome,
            WorkflowOutcome::Finished {
                state: Phase::Done,
                steps: 0
            }
        );
        assert_eq!(calls, 0);
    }

    #[test]
    fn zero_step_limit_stops_a_non_terminal_start_immediately() {
        let mut calls = 0_usize;
        let outcome = run_workflow(
            &mut calls,
            Phase::Draft,
            &[Phase::Done],
            0,
            &mut |calls: &mut usize, _phase: &Phase| {
                *calls = calls.saturating_add(1);
                Ok::<Phase, ()>(Phase::Review)
            },
        );
        assert_eq!(
            outcome,
            WorkflowOutcome::StepLimitReached {
                state: Phase::Draft,
                steps: 0
            }
        );
        assert_eq!(calls, 0);
    }

    #[test]
    fn step_limit_stops_a_machine_that_never_terminates() {
        let outcome = run_workflow(
            &mut (),
            0_u32,
            &[u32::MAX],
            3,
            &mut |_state: &mut (), value: &u32| Ok::<u32, ()>(value.saturating_add(1)),
        );
        assert_eq!(
            outcome,
            WorkflowOutcome::StepLimitReached { state: 3, steps: 3 }
        );
    }

    #[test]
    fn reaching_a_terminal_state_exactly_at_the_limit_finishes() {
        let outcome = run_workflow(
            &mut (),
            0_u32,
            &[2],
            2,
            &mut |_state: &mut (), value: &u32| Ok::<u32, ()>(value.saturating_add(1)),
        );
        assert_eq!(outcome, WorkflowOutcome::Finished { state: 2, steps: 2 });
    }

    #[test]
    fn failure_reports_the_state_the_failing_step_started_from() {
        let outcome = run_workflow(
            &mut (),
            Phase::Draft,
            &[Phase::Done],
            10,
            &mut |_state: &mut (), phase: &Phase| match phase {
                Phase::Draft => Ok(Phase::Review),
                Phase::Review => Err("review rejected"),
                Phase::Done => Ok(Phase::Done),
            },
        );
        assert_eq!(
            outcome,
            WorkflowOutcome::Failed {
                state: Phase::Review,
                steps: 1,
                error: "review rejected"
            }
        );
    }

    #[test]
    fn empty_terminal_set_runs_until_the_step_limit() {
        let outcome = run_workflow(
            &mut (),
            0_u32,
            &[],
            2,
            &mut |_state: &mut (), value: &u32| Ok::<u32, ()>(value.saturating_add(1)),
        );
        assert_eq!(
            outcome,
            WorkflowOutcome::StepLimitReached { state: 2, steps: 2 }
        );
    }
}
