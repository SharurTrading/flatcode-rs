//! Run work for the latest watched value only after a quiet period.

use std::future::Future;

use tokio::sync::watch;

/// Runs `run` for the latest watched value after each quiet period.
///
/// The value already in the channel when this starts is treated as seen:
/// only later changes trigger work. Each change starts a quiet period by
/// calling `make_quiet`; another change during that period restarts it by
/// calling `make_quiet` again, so a burst of changes produces one run for
/// the final value. Pass `|| tokio::time::sleep(duration)` for a trailing
/// debounce, or any caller-gated future in tests.
///
/// When every sender is dropped the loop returns the number of completed
/// runs. A value still inside its quiet period when the senders close is
/// not run, and dropping this future cancels a run already in progress.
pub async fn debounced_task<T, Q, R>(
    mut values: watch::Receiver<T>,
    mut make_quiet: impl FnMut() -> Q,
    mut run: impl FnMut(T) -> R,
) -> u64
where
    T: Clone,
    Q: Future<Output = ()>,
    R: Future<Output = ()>,
{
    values.mark_unchanged();
    let mut completed = 0_u64;
    loop {
        if values.changed().await.is_err() {
            return completed;
        }
        'quiet: loop {
            tokio::select! {
                biased;
                changed = values.changed() => {
                    if changed.is_err() {
                        return completed;
                    }
                }
                () = make_quiet() => break 'quiet,
            }
        }
        let latest = values.borrow().clone();
        run(latest).await;
        completed = completed.saturating_add(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Arc, Mutex, PoisonError};
    use tokio::sync::Notify;

    type Recorded = Arc<Mutex<Vec<i32>>>;

    fn recorder() -> Recorded {
        Arc::new(Mutex::new(Vec::new()))
    }

    fn recorded(recorded: &Recorded) -> Vec<i32> {
        recorded
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    fn recording_run(recorded: Recorded) -> impl FnMut(i32) -> std::future::Ready<()> {
        move |value| {
            recorded
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .push(value);
            std::future::ready(())
        }
    }

    async fn let_task_poll() {
        for _ in 0..8 {
            tokio::task::yield_now().await;
        }
    }

    #[tokio::test(flavor = "current_thread")]
    async fn burst_of_changes_runs_once_with_the_latest_value() {
        let (sender, receiver) = watch::channel(0_i32);
        let runs = recorder();
        let gate = Arc::new(Notify::new());
        let quiet_gate = Arc::clone(&gate);
        let task = tokio::spawn(debounced_task(
            receiver,
            move || {
                let gate = Arc::clone(&quiet_gate);
                async move { gate.notified().await }
            },
            recording_run(Arc::clone(&runs)),
        ));
        let_task_poll().await;
        sender.send(1).expect("receiver is alive");
        let_task_poll().await;
        sender.send(2).expect("receiver is alive");
        sender.send(3).expect("receiver is alive");
        let_task_poll().await;
        assert_eq!(recorded(&runs), Vec::<i32>::new());
        gate.notify_waiters();
        let_task_poll().await;
        drop(sender);
        assert_eq!(task.await.expect("debounced task finishes"), 1);
        assert_eq!(recorded(&runs), [3]);
    }

    #[tokio::test(flavor = "current_thread")]
    async fn sender_drop_ends_the_loop_without_a_run() {
        let (sender, receiver) = watch::channel(7_i32);
        let runs = recorder();
        let task = tokio::spawn(debounced_task(
            receiver,
            || std::future::ready(()),
            recording_run(Arc::clone(&runs)),
        ));
        let_task_poll().await;
        drop(sender);
        assert_eq!(task.await.expect("debounced task finishes"), 0);
        assert_eq!(recorded(&runs), Vec::<i32>::new());
    }

    #[tokio::test(flavor = "current_thread")]
    async fn initial_value_is_skipped_until_the_first_change() {
        let (sender, receiver) = watch::channel(7_i32);
        let runs = recorder();
        let task = tokio::spawn(debounced_task(
            receiver,
            || std::future::ready(()),
            recording_run(Arc::clone(&runs)),
        ));
        let_task_poll().await;
        assert_eq!(recorded(&runs), Vec::<i32>::new());
        sender.send(8).expect("receiver is alive");
        let_task_poll().await;
        drop(sender);
        assert_eq!(task.await.expect("debounced task finishes"), 1);
        assert_eq!(recorded(&runs), [8]);
    }

    #[tokio::test(flavor = "current_thread")]
    async fn spaced_changes_each_run_once_in_order() {
        let (sender, receiver) = watch::channel(0_i32);
        let runs = recorder();
        let task = tokio::spawn(debounced_task(
            receiver,
            || std::future::ready(()),
            recording_run(Arc::clone(&runs)),
        ));
        let_task_poll().await;
        sender.send(1).expect("receiver is alive");
        let_task_poll().await;
        assert_eq!(recorded(&runs), [1]);
        sender.send(2).expect("receiver is alive");
        let_task_poll().await;
        drop(sender);
        assert_eq!(task.await.expect("debounced task finishes"), 2);
        assert_eq!(recorded(&runs), [1, 2]);
    }

    #[tokio::test(flavor = "current_thread")]
    async fn closing_during_the_quiet_period_discards_the_pending_value() {
        let (sender, receiver) = watch::channel(0_i32);
        let runs = recorder();
        let task = tokio::spawn(debounced_task(
            receiver,
            std::future::pending::<()>,
            recording_run(Arc::clone(&runs)),
        ));
        let_task_poll().await;
        sender.send(9).expect("receiver is alive");
        let_task_poll().await;
        drop(sender);
        assert_eq!(task.await.expect("debounced task finishes"), 0);
        assert_eq!(recorded(&runs), Vec::<i32>::new());
    }
}
