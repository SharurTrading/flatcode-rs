//! Run a handler only inside its deadline budget and classify late finishes.

pub use crate::deadline_budget::DeadlineBudget;

/// How a budgeted handler call ended.
#[derive(Debug, PartialEq, Eq)]
pub enum BudgetOutcome<R, E> {
    /// The handler finished no later than the deadline tick.
    Done(R),
    /// The handler finished after the deadline tick.
    DoneLate(R),
    /// The budget was already expired, so the handler never ran.
    ExpiredBeforeStart,
    /// The handler ran and failed.
    Failed(E),
}

/// Runs `handler` when `budget` still has time at `now_tick`.
///
/// The handler reports the tick it finished at alongside its result,
/// because this component owns no clock. Finishing exactly at the
/// deadline tick counts as [`BudgetOutcome::Done`]; finishing later
/// yields [`BudgetOutcome::DoneLate`] with the result still returned,
/// since completed work cannot be rolled back and only the caller can
/// decide whether a late result still counts. When the budget is
/// already expired at `now_tick` the handler is not run at all, so no
/// work is spent on a result nobody can use.
///
/// ```
/// use app_components::timeout_budget_handler::{BudgetOutcome, DeadlineBudget, handle_within_budget};
/// let budget = DeadlineBudget::new(0, 10);
/// let outcome = handle_within_budget(&budget, 0, || Ok::<_, ()>(("ok", 10)));
/// assert_eq!(outcome, BudgetOutcome::Done("ok"));
/// let outcome = handle_within_budget(&budget, 10, || Ok::<_, ()>(("ok", 11)));
/// assert_eq!(outcome, BudgetOutcome::ExpiredBeforeStart);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub fn handle_within_budget<R, E>(
    budget: &DeadlineBudget,
    now_tick: u64,
    handler: impl FnOnce() -> Result<(R, u64), E>,
) -> BudgetOutcome<R, E> {
    if budget.is_expired(now_tick) {
        return BudgetOutcome::ExpiredBeforeStart;
    }
    match handler() {
        Ok((result, finished_tick)) if finished_tick <= budget.deadline_tick() => {
            BudgetOutcome::Done(result)
        }
        Ok((result, _finished_tick)) => BudgetOutcome::DoneLate(result),
        Err(error) => BudgetOutcome::Failed(error),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    #[test]
    fn finishing_before_the_deadline_is_done() {
        let budget = DeadlineBudget::new(100, 50);
        let outcome = handle_within_budget(&budget, 100, || Ok::<_, ()>(("early", 120)));
        assert_eq!(outcome, BudgetOutcome::Done("early"));
    }

    #[test]
    fn finishing_exactly_at_the_deadline_tick_is_done() {
        let budget = DeadlineBudget::new(100, 50);
        let outcome = handle_within_budget(&budget, 149, || Ok::<_, ()>(("exact", 150)));
        assert_eq!(outcome, BudgetOutcome::Done("exact"));
    }

    #[test]
    fn finishing_after_the_deadline_is_done_late_with_the_result() {
        let budget = DeadlineBudget::new(100, 50);
        let outcome = handle_within_budget(&budget, 100, || Ok::<_, ()>(("late", 151)));
        assert_eq!(outcome, BudgetOutcome::DoneLate("late"));
    }

    #[test]
    fn an_expired_budget_never_runs_the_handler() {
        let ran = Cell::new(false);
        let budget = DeadlineBudget::new(100, 50);
        let outcome = handle_within_budget(&budget, 150, || {
            ran.set(true);
            Ok::<_, ()>(("wasted", 150))
        });
        assert_eq!(outcome, BudgetOutcome::ExpiredBeforeStart);
        assert!(!ran.get());
        let zero = DeadlineBudget::new(7, 0);
        let outcome = handle_within_budget(&zero, 7, || {
            ran.set(true);
            Ok::<_, ()>(("wasted", 7))
        });
        assert_eq!(outcome, BudgetOutcome::ExpiredBeforeStart);
        assert!(!ran.get());
    }

    #[test]
    fn handler_failure_is_failed_with_its_error() {
        let budget = DeadlineBudget::new(0, 10);
        let outcome: BudgetOutcome<&str, &str> = handle_within_budget(&budget, 0, || Err("boom"));
        assert_eq!(outcome, BudgetOutcome::Failed("boom"));
    }

    #[test]
    fn starting_on_the_last_live_tick_still_runs() {
        let budget = DeadlineBudget::new(100, 50);
        let outcome = handle_within_budget(&budget, 149, || Ok::<_, ()>(("quick", 149)));
        assert_eq!(outcome, BudgetOutcome::Done("quick"));
    }
}
