//! Dispatch due retry-queue items, rescheduling or exhausting failures.

use std::hash::Hash;

use crate::deadline_backoff::DeadlineBackoffConfigError;
use crate::retry_queue::{FailureOutcome, RetryQueue};

/// What one dispatch cycle did with the items that were due.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DueReport {
    /// Items sent successfully and removed from the queue.
    pub sent: usize,
    /// Items whose send failed and that were rescheduled by backoff.
    pub rescheduled: usize,
    /// Items whose send failed and that exhausted their backoff now.
    pub exhausted_now: usize,
}

/// Sends retry-queue items as they come due, one cycle at a time.
///
/// The queue owns the per-item backoff and deadline. A cycle collects the
/// due items first, sends each one in due order, and only then applies
/// the outcomes: successes leave the queue, failures either reschedule
/// under their own backoff or move to the exhausted list. Collecting
/// outcomes before mutating keeps a send callback from observing a
/// half-applied cycle, and a failure in one item never skips another.
#[derive(Debug)]
pub struct ScheduledDispatcher<K, T> {
    queue: RetryQueue<K, T>,
}

impl<K: Eq + Hash + Clone, T> ScheduledDispatcher<K, T> {
    /// Creates an empty dispatcher with the shared backoff configuration.
    ///
    /// # Errors
    /// Returns the [`DeadlineBackoffConfigError`] from the queue when the
    /// first delay is zero or the maximum delay is below it.
    pub fn new(
        first_delay_ticks: u64,
        max_delay_ticks: u64,
        deadline_tick: u64,
    ) -> Result<Self, DeadlineBackoffConfigError> {
        Ok(Self {
            queue: RetryQueue::new(first_delay_ticks, max_delay_ticks, deadline_tick)?,
        })
    }

    /// Starts retrying an item that failed at `failed_at_tick`.
    ///
    /// # Errors
    /// Returns the key and item unchanged when the key is already
    /// pending. Returns `Ok(None)` when even the first retry would pass
    /// the deadline and the item went straight to the exhausted list.
    pub fn submit(&mut self, key: K, item: T, failed_at_tick: u64) -> Result<Option<u64>, (K, T)> {
        self.queue.schedule(key, item, failed_at_tick)
    }

    /// Sends every item due at or before `now_tick` once, in due order.
    ///
    /// The send error type is the caller's; only success or failure is
    /// recorded here, so mapping or logging errors stays in the callback.
    pub fn dispatch_due<E>(
        &mut self,
        now_tick: u64,
        send: &mut impl FnMut(&K, &T) -> Result<(), E>,
    ) -> DueReport {
        let mut outcomes: Vec<(K, bool)> = Vec::new();
        for (key, item) in &self.queue.due(now_tick) {
            outcomes.push((key.clone(), send(key, item).is_ok()));
        }
        let mut report = DueReport {
            sent: 0,
            rescheduled: 0,
            exhausted_now: 0,
        };
        for (key, sent) in outcomes {
            if sent {
                self.queue.remove(&key);
                report.sent = report.sent.saturating_add(1);
            } else {
                match self.queue.record_failure(&key, now_tick) {
                    Some(FailureOutcome::RetryAt(_)) => {
                        report.rescheduled = report.rescheduled.saturating_add(1);
                    }
                    Some(FailureOutcome::Exhausted) => {
                        report.exhausted_now = report.exhausted_now.saturating_add(1);
                    }
                    None => {}
                }
            }
        }
        report
    }

    /// Takes every exhausted item in exhaustion order, leaving none.
    pub fn take_exhausted(&mut self) -> Vec<(K, T)> {
        self.queue.take_exhausted()
    }

    /// Returns how many items still await a further attempt.
    #[must_use]
    pub fn pending_count(&self) -> usize {
        self.queue.pending_count()
    }

    /// Returns how many items exhausted backoff and wait to be taken.
    #[must_use]
    pub fn exhausted_count(&self) -> usize {
        self.queue.exhausted_count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dispatcher() -> ScheduledDispatcher<&'static str, char> {
        ScheduledDispatcher::new(10, 100, 1_000).expect("valid backoff configuration")
    }

    #[test]
    fn new_passes_through_backoff_configuration_errors() {
        assert_eq!(
            ScheduledDispatcher::<u8, u8>::new(0, 10, 100).expect_err("zero first delay"),
            DeadlineBackoffConfigError::ZeroFirstDelay
        );
    }

    #[test]
    fn successful_dispatch_removes_the_due_item() {
        let mut dispatcher = dispatcher();
        assert_eq!(dispatcher.submit("a", 'x', 0), Ok(Some(10)));
        let mut sent_to = Vec::new();
        let report = dispatcher.dispatch_due(10, &mut |key, _item| {
            sent_to.push(*key);
            Ok::<(), &str>(())
        });
        assert_eq!(
            report,
            DueReport {
                sent: 1,
                rescheduled: 0,
                exhausted_now: 0
            }
        );
        assert_eq!(sent_to, ["a"]);
        assert_eq!(dispatcher.pending_count(), 0);
    }

    #[test]
    fn failed_dispatch_reschedules_under_backoff_not_at_once() {
        let mut dispatcher = dispatcher();
        assert_eq!(dispatcher.submit("a", 'x', 0), Ok(Some(10)));
        let report = dispatcher.dispatch_due(10, &mut |_key, _item| Err::<(), _>("down"));
        assert_eq!(report.rescheduled, 1);
        assert_eq!(dispatcher.pending_count(), 1);
        // Backoff doubled to 20 ticks, so the item is not due again at 10.
        let mut sends = 0_usize;
        let report = dispatcher.dispatch_due(10, &mut |_key, _item| {
            sends = sends.saturating_add(1);
            Ok::<(), &str>(())
        });
        assert_eq!(report.sent, 0);
        assert_eq!(sends, 0);
        let report = dispatcher.dispatch_due(30, &mut |_key, _item| Ok::<(), &str>(()));
        assert_eq!(report.sent, 1);
        assert_eq!(dispatcher.pending_count(), 0);
    }

    #[test]
    fn failed_dispatch_past_the_deadline_exhausts_the_item() {
        let mut dispatcher =
            ScheduledDispatcher::new(10, 100, 25).expect("valid backoff configuration");
        assert_eq!(dispatcher.submit("a", 'x', 0), Ok(Some(10)));
        let report = dispatcher.dispatch_due(10, &mut |_key, _item| Err::<(), _>("down"));
        assert_eq!(
            report,
            DueReport {
                sent: 0,
                rescheduled: 0,
                exhausted_now: 1
            }
        );
        assert_eq!(dispatcher.pending_count(), 0);
        assert_eq!(dispatcher.exhausted_count(), 1);
        assert_eq!(dispatcher.take_exhausted(), [("a", 'x')]);
        assert_eq!(dispatcher.take_exhausted(), Vec::new());
    }

    #[test]
    fn items_not_yet_due_are_never_sent() {
        let mut dispatcher = dispatcher();
        assert_eq!(dispatcher.submit("a", 'x', 0), Ok(Some(10)));
        let mut sends = 0_usize;
        let report = dispatcher.dispatch_due(9, &mut |_key, _item| {
            sends = sends.saturating_add(1);
            Ok::<(), &str>(())
        });
        assert_eq!(
            report,
            DueReport {
                sent: 0,
                rescheduled: 0,
                exhausted_now: 0
            }
        );
        assert_eq!(sends, 0);
        assert_eq!(dispatcher.pending_count(), 1);
    }

    #[test]
    fn one_cycle_reports_mixed_outcomes_in_due_order() {
        let mut dispatcher = dispatcher();
        assert_eq!(dispatcher.submit("ok", 'o', 0), Ok(Some(10)));
        assert_eq!(dispatcher.submit("bad", 'b', 0), Ok(Some(10)));
        assert_eq!(dispatcher.submit("dup", 'd', 0), Ok(Some(10)));
        assert_eq!(dispatcher.submit("dup", 'z', 0), Err(("dup", 'z')));
        let mut order = Vec::new();
        let report = dispatcher.dispatch_due(10, &mut |key, _item| {
            order.push(*key);
            if *key == "bad" { Err("down") } else { Ok(()) }
        });
        assert_eq!(order, ["ok", "bad", "dup"]);
        assert_eq!(
            report,
            DueReport {
                sent: 2,
                rescheduled: 1,
                exhausted_now: 0
            }
        );
        assert_eq!(dispatcher.pending_count(), 1);
    }
}
