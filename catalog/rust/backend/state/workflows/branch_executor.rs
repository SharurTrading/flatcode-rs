//! Sequential evaluation of named branches against a parallel join.

use crate::parallel_join::{JoinProgress, ParallelJoin};
use std::fmt;

/// Two branches claimed the same name, so no branch ran.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DuplicateBranch {
    /// The duplicated branch name.
    pub name: &'static str,
}

impl fmt::Display for DuplicateBranch {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "duplicate branch name {:?}", self.name)
    }
}

impl std::error::Error for DuplicateBranch {}

/// One named branch: a function over shared state.
#[derive(Debug, Clone, Copy)]
pub struct Branch<S, E> {
    /// Unique branch name, also its join key.
    pub name: &'static str,
    /// The branch body. An `Err` fails the join and stops the run.
    pub run: fn(&mut S) -> Result<(), E>,
}

/// What happened to every branch in one execution.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BranchReport<E> {
    /// Branches that completed, in execution order.
    pub completed: Vec<&'static str>,
    /// The branch that failed and its error, if any.
    pub failed: Option<(&'static str, E)>,
    /// Branches after the failure that never ran, in slice order.
    pub not_run: Vec<&'static str>,
    /// Whether the join is ready: every branch completed, none failed.
    pub join_ready: bool,
}

/// Runs branches in slice order and reports them through a parallel join.
///
/// This is a sequential evaluation of a parallel join: branch bodies run
/// one at a time over `state`, but completion is tracked with
/// [`ParallelJoin`], so readiness means every registered branch completed.
/// The first failing branch fails the join and stops the run; later
/// branches are reported as not run and their bodies never execute. An
/// empty branch list yields an empty report whose join is not ready.
///
/// # Errors
/// Returns [`DuplicateBranch`] without running anything when two branches
/// share a name.
///
/// # Panics
/// Propagates panics from branch bodies.
pub fn execute_branches<S, E>(
    state: &mut S,
    branches: &[Branch<S, E>],
) -> Result<BranchReport<E>, DuplicateBranch> {
    let mut join: ParallelJoin<&'static str> = ParallelJoin::new();
    for branch in branches {
        join.register(branch.name)
            .map_err(|name| DuplicateBranch { name })?;
    }

    let mut report = BranchReport {
        completed: Vec::new(),
        failed: None,
        not_run: Vec::new(),
        join_ready: false,
    };
    let mut last_progress: Option<JoinProgress> = None;
    for (index, branch) in branches.iter().enumerate() {
        match (branch.run)(state) {
            Ok(()) => {
                last_progress = Some(join.complete(&branch.name));
                report.completed.push(branch.name);
            }
            Err(error) => {
                last_progress = Some(join.fail(&branch.name));
                report.failed = Some((branch.name, error));
                report.not_run = branches
                    .get(index.saturating_add(1)..)
                    .unwrap_or(&[])
                    .iter()
                    .map(|remaining| remaining.name)
                    .collect();
                break;
            }
        }
    }
    report.join_ready = join.is_ready() || matches!(last_progress, Some(JoinProgress::Ready));
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_branches_complete_in_slice_order_and_join_is_ready() {
        let mut log: Vec<&str> = Vec::new();
        let branches: Vec<Branch<Vec<&str>, &str>> = vec![
            Branch {
                name: "first",
                run: |state| {
                    state.push("first");
                    Ok(())
                },
            },
            Branch {
                name: "second",
                run: |state| {
                    state.push("second");
                    Ok(())
                },
            },
        ];
        let report = execute_branches(&mut log, &branches).expect("unique names");
        assert_eq!(report.completed, vec!["first", "second"]);
        assert_eq!(report.failed, None);
        assert_eq!(report.not_run, Vec::<&str>::new());
        assert!(report.join_ready);
        assert_eq!(log, vec!["first", "second"]);
    }

    #[test]
    fn failure_stops_later_branches_and_reports_them_not_run() {
        let mut calls = 0_u32;
        let branches: Vec<Branch<u32, &str>> = vec![
            Branch {
                name: "ok",
                run: |state| {
                    *state += 1;
                    Ok(())
                },
            },
            Branch {
                name: "bad",
                run: |state| {
                    *state += 1;
                    Err("boom")
                },
            },
            Branch {
                name: "never",
                run: |state| {
                    *state += 100;
                    Ok(())
                },
            },
        ];
        let report = execute_branches(&mut calls, &branches).expect("unique names");
        assert_eq!(report.completed, vec!["ok"]);
        assert_eq!(report.failed, Some(("bad", "boom")));
        assert_eq!(report.not_run, vec!["never"]);
        assert!(!report.join_ready);
        assert_eq!(calls, 2);
    }

    #[test]
    fn duplicate_names_run_nothing() {
        let mut calls = 0_u32;
        let branches: Vec<Branch<u32, &str>> = vec![
            Branch {
                name: "same",
                run: |state| {
                    *state += 1;
                    Ok(())
                },
            },
            Branch {
                name: "same",
                run: |state| {
                    *state += 1;
                    Ok(())
                },
            },
        ];
        assert_eq!(
            execute_branches(&mut calls, &branches),
            Err(DuplicateBranch { name: "same" })
        );
        assert_eq!(calls, 0);
    }

    #[test]
    fn empty_branch_list_is_not_ready() {
        let mut state = 7_u32;
        let branches: Vec<Branch<u32, &str>> = Vec::new();
        let report = execute_branches(&mut state, &branches).expect("no duplicates");
        assert_eq!(report.completed, Vec::<&str>::new());
        assert_eq!(report.failed, None);
        assert!(!report.join_ready);
        assert_eq!(state, 7);
    }

    #[test]
    fn first_branch_failure_leaves_everything_else_not_run() {
        let mut state = String::new();
        let branches: Vec<Branch<String, u8>> = vec![
            Branch {
                name: "bad",
                run: |_| Err(9),
            },
            Branch {
                name: "later",
                run: |state| {
                    state.push('x');
                    Ok(())
                },
            },
        ];
        let report = execute_branches(&mut state, &branches).expect("unique names");
        assert_eq!(report.completed, Vec::<&str>::new());
        assert_eq!(report.failed, Some(("bad", 9)));
        assert_eq!(report.not_run, vec!["later"]);
        assert_eq!(state, "");
    }

    #[test]
    fn single_branch_success_makes_the_join_ready() {
        let mut state = 0_u32;
        let branches: Vec<Branch<u32, &str>> = vec![Branch {
            name: "only",
            run: |state| {
                *state = 42;
                Ok(())
            },
        }];
        let report = execute_branches(&mut state, &branches).expect("unique names");
        assert!(report.join_ready);
        assert_eq!(state, 42);
        assert!(
            DuplicateBranch { name: "x" }
                .to_string()
                .contains("duplicate")
        );
    }
}
