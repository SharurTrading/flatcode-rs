//! Signal a drain once, then give every owned task its own grace period.

use std::future::Future;

use crate::owned_task::OwnedTask;
use crate::shutdown_signal::ShutdownTrigger;
use crate::task_grace_period::{GraceOutcome, task_grace_period};

/// Drains through `trigger` and joins each task under a fresh deadline.
///
/// Tasks are handled sequentially and outcomes are collected in input
/// order. Because each task receives its own deadline from `make_deadline`,
/// the total wait can approach the sum of all grace periods: task _n_ only
/// starts its grace wait after task _n_ − 1 has been joined. Workers should
/// observe the drain via their shutdown listeners and finish promptly.
/// Keep a trigger alive for the whole call; dropping every trigger signals
/// abort to listeners instead.
pub async fn coordinate_shutdown<T, D, F>(
    trigger: &ShutdownTrigger,
    tasks: Vec<OwnedTask<T>>,
    mut make_deadline: F,
) -> Vec<GraceOutcome<T>>
where
    T: Send + 'static,
    D: Future<Output = ()>,
    F: FnMut() -> D,
{
    trigger.drain();
    let mut outcomes = Vec::with_capacity(tasks.len());
    for mut task in tasks {
        outcomes.push(task_grace_period(&mut task, make_deadline()).await);
    }
    outcomes
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shutdown_signal::{ShutdownMode, shutdown_signal};
    use std::cell::Cell;
    use std::future::{pending, ready};
    use std::rc::Rc;

    #[tokio::test(flavor = "current_thread")]
    async fn worker_finishing_on_drain_is_joined_with_its_value() {
        let (trigger, mut listener) = shutdown_signal();
        let worker = OwnedTask::spawn(async move {
            listener.wait_for_shutdown().await;
            42
        });
        let outcomes = coordinate_shutdown(&trigger, vec![worker], pending).await;
        assert!(matches!(
            outcomes.as_slice(),
            [GraceOutcome::Finished(Some(Ok(42)))]
        ));
    }

    #[tokio::test(flavor = "current_thread")]
    async fn task_ignoring_drain_is_aborted_at_its_grace_deadline() {
        let (trigger, _listener) = shutdown_signal();
        let stubborn = OwnedTask::spawn(pending::<()>());
        let outcomes = coordinate_shutdown(&trigger, vec![stubborn], || ready(())).await;
        assert!(matches!(
            outcomes.as_slice(),
            [GraceOutcome::Deadline(Some(Err(error)))] if error.is_cancelled()
        ));
    }

    #[tokio::test(flavor = "current_thread")]
    async fn empty_task_list_still_signals_drain() {
        let (trigger, mut listener) = shutdown_signal();
        let outcomes = coordinate_shutdown::<(), _, _>(&trigger, Vec::new(), pending).await;
        assert!(outcomes.is_empty());
        assert_eq!(listener.wait_for_shutdown().await, ShutdownMode::Drain);
    }

    #[tokio::test(flavor = "current_thread")]
    async fn outcomes_keep_input_order_with_a_fresh_deadline_per_task() {
        let (trigger, _listener) = shutdown_signal();
        let deadlines_made = Rc::new(Cell::new(0usize));
        let counter = Rc::clone(&deadlines_made);
        let tasks = vec![
            OwnedTask::spawn(ready(1)),
            OwnedTask::spawn(ready(2)),
            OwnedTask::spawn(ready(3)),
        ];
        let outcomes = coordinate_shutdown(&trigger, tasks, move || {
            counter.set(counter.get().saturating_add(1));
            pending()
        })
        .await;
        assert_eq!(deadlines_made.get(), 3);
        let values: Vec<i32> = outcomes
            .into_iter()
            .map(|outcome| match outcome {
                GraceOutcome::Finished(Some(Ok(value))) => value,
                GraceOutcome::Finished(_) | GraceOutcome::Deadline(_) => -1,
            })
            .collect();
        assert_eq!(values, vec![1, 2, 3]);
    }

    #[tokio::test(flavor = "current_thread")]
    async fn draining_continues_past_a_panicking_task() {
        let (trigger, _listener) = shutdown_signal();
        let panicking = OwnedTask::spawn(async {
            panic!("worker failed");
        });
        let healthy = OwnedTask::spawn(ready(9));
        let outcomes = coordinate_shutdown(&trigger, vec![panicking, healthy], pending).await;
        assert!(matches!(
            outcomes.as_slice(),
            [
                GraceOutcome::Finished(Some(Err(error))),
                GraceOutcome::Finished(Some(Ok(9)))
            ] if error.is_panic()
        ));
    }

    #[tokio::test(flavor = "current_thread")]
    async fn every_stubborn_task_is_aborted_not_just_the_first() {
        let (trigger, _listener) = shutdown_signal();
        let tasks = vec![
            OwnedTask::spawn(pending::<()>()),
            OwnedTask::spawn(pending::<()>()),
        ];
        let outcomes = coordinate_shutdown(&trigger, tasks, || ready(())).await;
        assert_eq!(outcomes.len(), 2);
        assert!(outcomes.iter().all(|outcome| matches!(
            outcome,
            GraceOutcome::Deadline(Some(Err(error))) if error.is_cancelled()
        )));
    }
}
