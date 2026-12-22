//! One leased outbox dispatch cycle with per-entry send outcomes.

use std::hash::Hash;

use crate::outbox_relay::{NackOutcome, OutboxRelay, ZeroMaxAttempts};

/// Outcome counts from one [`OutboxDispatcher::dispatch_cycle`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DispatchReport {
    delivered: usize,
    retry_pending: usize,
    moved_to_dead: usize,
}

impl DispatchReport {
    /// Returns how many leased entries were sent and acknowledged.
    #[must_use]
    pub const fn delivered(&self) -> usize {
        self.delivered
    }

    /// Returns how many failed entries remain pending for another attempt.
    #[must_use]
    pub const fn retry_pending(&self) -> usize {
        self.retry_pending
    }

    /// Returns how many failed entries exhausted their attempts and died.
    #[must_use]
    pub const fn moved_to_dead(&self) -> usize {
        self.moved_to_dead
    }
}

/// Drives an [`OutboxRelay`] through caller-run dispatch cycles.
///
/// A cycle leases one batch, offers each payload to the caller's `send`
/// closure exactly once, and then acknowledges successes and negatively
/// acknowledges failures. Outcomes are collected while the leased
/// payload borrows are alive and applied only after every send returns,
/// so a send never observes partially applied cycle bookkeeping.
#[derive(Debug)]
pub struct OutboxDispatcher<K: Eq + Hash + Clone, T> {
    relay: OutboxRelay<K, T>,
}

impl<K: Eq + Hash + Clone, T> OutboxDispatcher<K, T> {
    /// Creates an empty dispatcher with a positive per-entry attempt limit.
    ///
    /// # Errors
    /// Returns [`ZeroMaxAttempts`] if `max_attempts` is zero.
    pub fn new(max_attempts: usize) -> Result<Self, ZeroMaxAttempts> {
        Ok(Self {
            relay: OutboxRelay::new(max_attempts)?,
        })
    }

    /// Queues a payload under a unique pending id.
    ///
    /// # Errors
    /// Returns the id and payload unchanged if the id is already pending.
    pub fn enqueue(&mut self, id: K, payload: T) -> Result<(), (K, T)> {
        self.relay.enqueue(id, payload)
    }

    /// Leases one batch and sends each entry, counting the outcomes.
    ///
    /// A successful send acknowledges its entry. A failed send counts as
    /// retry pending, or as moved to dead when that failure reaches the
    /// attempt limit. The contents of a send error are not retained.
    pub fn dispatch_cycle<E>(
        &mut self,
        batch_size: usize,
        now_tick: u64,
        lease_ticks: u64,
        send: &mut impl FnMut(&K, &T) -> Result<(), E>,
    ) -> DispatchReport {
        let mut outcomes: Vec<(K, bool)> = Vec::new();
        {
            let leased = self.relay.lease_batch(batch_size, now_tick, lease_ticks);
            for (id, payload) in &leased {
                let delivered = send(id, payload).is_ok();
                outcomes.push((id.clone(), delivered));
            }
        }
        let mut report = DispatchReport {
            delivered: 0,
            retry_pending: 0,
            moved_to_dead: 0,
        };
        for (id, delivered) in outcomes {
            if delivered {
                if self.relay.ack(&id).is_some() {
                    report.delivered = report.delivered.saturating_add(1);
                }
            } else {
                match self.relay.nack(&id) {
                    NackOutcome::RetryPending => {
                        report.retry_pending = report.retry_pending.saturating_add(1);
                    }
                    NackOutcome::MovedToDead => {
                        report.moved_to_dead = report.moved_to_dead.saturating_add(1);
                    }
                    NackOutcome::Unknown => {}
                }
            }
        }
        report
    }

    /// Drains the dead list, returning entries in the order they died.
    pub fn take_dead(&mut self) -> Vec<(K, T)> {
        self.relay.take_dead()
    }

    /// Returns how many entries are still pending delivery.
    #[must_use]
    pub fn pending_count(&self) -> usize {
        self.relay.pending_count()
    }

    /// Returns whether no entries are pending delivery.
    #[must_use]
    pub fn is_idle(&self) -> bool {
        self.relay.pending_count() == 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dispatcher_with(max_attempts: usize, ids: &[&str]) -> OutboxDispatcher<String, String> {
        let mut dispatcher = OutboxDispatcher::new(max_attempts).expect("positive attempt limit");
        for id in ids {
            dispatcher
                .enqueue((*id).to_owned(), format!("payload-{id}"))
                .expect("fresh id enqueues");
        }
        dispatcher
    }

    #[test]
    fn rejects_zero_max_attempts() {
        assert!(matches!(
            OutboxDispatcher::<String, String>::new(0),
            Err(ZeroMaxAttempts)
        ));
    }

    #[test]
    fn successful_cycle_delivers_and_drains_everything() {
        let mut dispatcher = dispatcher_with(2, &["a", "b"]);
        let mut sent: Vec<String> = Vec::new();
        let report = dispatcher.dispatch_cycle(10, 0, 5, &mut |id: &String, payload: &String| {
            sent.push(format!("{id}:{payload}"));
            Ok::<(), ()>(())
        });
        assert_eq!(report.delivered(), 2);
        assert_eq!(report.retry_pending(), 0);
        assert_eq!(report.moved_to_dead(), 0);
        assert_eq!(sent, ["a:payload-a", "b:payload-b"]);
        assert_eq!(dispatcher.pending_count(), 0);
        assert!(dispatcher.is_idle());
        assert_eq!(dispatcher.take_dead(), [] as [(String, String); 0]);
    }

    #[test]
    fn failed_send_stays_retry_pending_below_the_limit() {
        let mut dispatcher = dispatcher_with(2, &["a"]);
        let report = dispatcher.dispatch_cycle(10, 0, 5, &mut |_id: &String, _payload: &String| {
            Err::<(), ()>(())
        });
        assert_eq!(report.delivered(), 0);
        assert_eq!(report.retry_pending(), 1);
        assert_eq!(report.moved_to_dead(), 0);
        assert_eq!(dispatcher.pending_count(), 1);
        assert!(!dispatcher.is_idle());
        let report = dispatcher.dispatch_cycle(10, 1, 5, &mut |_id: &String, _payload: &String| {
            Ok::<(), ()>(())
        });
        assert_eq!(report.delivered(), 1);
        assert!(dispatcher.is_idle());
    }

    #[test]
    fn failure_at_the_attempt_limit_moves_to_dead() {
        let mut dispatcher = dispatcher_with(1, &["a"]);
        let report = dispatcher.dispatch_cycle(10, 0, 5, &mut |_id: &String, _payload: &String| {
            Err::<(), ()>(())
        });
        assert_eq!(report.delivered(), 0);
        assert_eq!(report.retry_pending(), 0);
        assert_eq!(report.moved_to_dead(), 1);
        assert!(dispatcher.is_idle());
        assert_eq!(
            dispatcher.take_dead(),
            [("a".to_owned(), "payload-a".to_owned())]
        );
        assert_eq!(dispatcher.take_dead(), [] as [(String, String); 0]);
    }

    #[test]
    fn mixed_outcomes_are_counted_separately() {
        let mut dispatcher = dispatcher_with(1, &["ok", "bad"]);
        let report = dispatcher.dispatch_cycle(10, 0, 5, &mut |id: &String, _payload: &String| {
            if id == "ok" { Ok(()) } else { Err(()) }
        });
        assert_eq!(report.delivered(), 1);
        assert_eq!(report.retry_pending(), 0);
        assert_eq!(report.moved_to_dead(), 1);
        assert_eq!(
            dispatcher.take_dead(),
            [("bad".to_owned(), "payload-bad".to_owned())]
        );
    }

    #[test]
    fn batch_size_limits_one_cycle() {
        let mut dispatcher = dispatcher_with(3, &["a", "b", "c"]);
        let report = dispatcher.dispatch_cycle(2, 0, 5, &mut |_id: &String, _payload: &String| {
            Ok::<(), ()>(())
        });
        assert_eq!(report.delivered(), 2);
        assert_eq!(dispatcher.pending_count(), 1);
        let report = dispatcher.dispatch_cycle(2, 1, 5, &mut |_id: &String, _payload: &String| {
            Ok::<(), ()>(())
        });
        assert_eq!(report.delivered(), 1);
        assert!(dispatcher.is_idle());
    }

    #[test]
    fn empty_cycle_reports_zeroes_and_duplicate_enqueue_is_returned() {
        let mut dispatcher = dispatcher_with(2, &["a"]);
        assert_eq!(
            dispatcher.enqueue("a".to_owned(), "other".to_owned()),
            Err(("a".to_owned(), "other".to_owned()))
        );
        let report = dispatcher.dispatch_cycle(0, 0, 5, &mut |_id: &String, _payload: &String| {
            Ok::<(), ()>(())
        });
        assert_eq!(report.delivered(), 0);
        assert_eq!(report.retry_pending(), 0);
        assert_eq!(report.moved_to_dead(), 0);
        assert_eq!(dispatcher.pending_count(), 1);
    }
}
