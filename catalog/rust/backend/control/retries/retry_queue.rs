//! Hold failed items under per-item deadline backoff until due or exhausted.

use std::collections::HashMap;
use std::hash::Hash;

use crate::deadline_backoff::{DeadlineBackoff, DeadlineBackoffConfigError};

/// Outcome of recording another failure for a pending item.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FailureOutcome {
    /// The item is due again at the given tick.
    RetryAt(u64),
    /// Backoff passed the deadline, so the item moved to the exhausted list.
    Exhausted,
}

#[derive(Debug)]
struct Pending<T> {
    item: T,
    backoff: DeadlineBackoff,
    next_tick: u64,
    insertion: u64,
}

/// A keyed retry queue giving every item its own [`DeadlineBackoff`].
///
/// Scheduling a failure computes the item's first retry tick at once:
/// an item whose first retry would already pass the deadline never
/// becomes pending and goes straight to the exhausted list. Each
/// further recorded failure advances only that item's backoff, which
/// doubles per item up to the shared maximum and shared deadline.
/// Exhausted items are kept in exhaustion order until taken; nothing
/// is dropped silently.
#[derive(Debug)]
pub struct RetryQueue<K, T> {
    first_delay_ticks: u64,
    max_delay_ticks: u64,
    deadline_tick: u64,
    pending: HashMap<K, Pending<T>>,
    exhausted: Vec<(K, T)>,
    next_insertion: u64,
}

impl<K: Eq + Hash + Clone, T> RetryQueue<K, T> {
    /// Creates an empty queue with the shared backoff configuration.
    ///
    /// # Errors
    /// Returns the [`DeadlineBackoff`] configuration error if the
    /// first delay is zero or the maximum delay is below it.
    pub fn new(
        first_delay_ticks: u64,
        max_delay_ticks: u64,
        deadline_tick: u64,
    ) -> Result<Self, DeadlineBackoffConfigError> {
        // Validate once here so per-item schedules always construct.
        let _probe = DeadlineBackoff::new(first_delay_ticks, max_delay_ticks, deadline_tick)?;
        Ok(Self {
            first_delay_ticks,
            max_delay_ticks,
            deadline_tick,
            pending: HashMap::new(),
            exhausted: Vec::new(),
            next_insertion: 0,
        })
    }

    /// Starts retrying an item that failed at `failed_at_tick`.
    ///
    /// Returns the first retry tick, or `Ok(None)` when even the first
    /// retry would pass the deadline, in which case the item moves
    /// straight to the exhausted list.
    ///
    /// # Errors
    /// Returns the key and item unchanged when the key is already
    /// pending; record the failure against the pending entry instead.
    pub fn schedule(
        &mut self,
        key: K,
        item: T,
        failed_at_tick: u64,
    ) -> Result<Option<u64>, (K, T)> {
        if self.pending.contains_key(&key) {
            return Err((key, item));
        }
        let mut backoff = match DeadlineBackoff::new(
            self.first_delay_ticks,
            self.max_delay_ticks,
            self.deadline_tick,
        ) {
            Ok(backoff) => backoff,
            Err(_config) => return Err((key, item)),
        };
        if let Some(next_tick) = backoff.next_attempt_tick(failed_at_tick) {
            let insertion = self.next_insertion;
            self.next_insertion = insertion.saturating_add(1);
            self.pending.insert(
                key,
                Pending {
                    item,
                    backoff,
                    next_tick,
                    insertion,
                },
            );
            Ok(Some(next_tick))
        } else {
            self.exhausted.push((key, item));
            Ok(None)
        }
    }

    /// Advances one pending item's backoff after it failed again.
    ///
    /// Returns the next [`FailureOutcome`], moving the item to the
    /// exhausted list when backoff passes the deadline. Returns `None`
    /// when the key is not pending.
    pub fn record_failure(&mut self, key: &K, failed_at_tick: u64) -> Option<FailureOutcome> {
        let pending = self.pending.get_mut(key)?;
        if let Some(next_tick) = pending.backoff.next_attempt_tick(failed_at_tick) {
            pending.next_tick = next_tick;
            Some(FailureOutcome::RetryAt(next_tick))
        } else {
            let finished = self.pending.remove(key)?;
            self.exhausted.push((key.clone(), finished.item));
            Some(FailureOutcome::Exhausted)
        }
    }

    /// Returns pending items due at or before `now_tick`.
    ///
    /// Items are ordered by their retry tick, then by the order they
    /// were scheduled, so the longest-waiting retry runs first.
    #[must_use]
    pub fn due(&self, now_tick: u64) -> Vec<(K, &T)> {
        let mut due: Vec<(&K, &Pending<T>)> = self
            .pending
            .iter()
            .filter(|(_key, pending)| pending.next_tick <= now_tick)
            .collect();
        due.sort_by(|(_left_key, left), (_right_key, right)| {
            left.next_tick
                .cmp(&right.next_tick)
                .then_with(|| left.insertion.cmp(&right.insertion))
        });
        due.into_iter()
            .map(|(key, pending)| (key.clone(), &pending.item))
            .collect()
    }

    /// Removes and returns a pending item, for example after success.
    pub fn remove(&mut self, key: &K) -> Option<T> {
        self.pending.remove(key).map(|pending| pending.item)
    }

    /// Takes every exhausted item in exhaustion order, leaving none behind.
    pub fn take_exhausted(&mut self) -> Vec<(K, T)> {
        std::mem::take(&mut self.exhausted)
    }

    /// Returns how many items still await a further retry.
    #[must_use]
    pub fn pending_count(&self) -> usize {
        self.pending.len()
    }

    /// Returns how many items exhausted their backoff and wait to be taken.
    #[must_use]
    pub fn exhausted_count(&self) -> usize {
        self.exhausted.len()
    }

    /// Returns the next retry tick of a pending item, if any.
    #[must_use]
    pub fn next_tick_of(&self, key: &K) -> Option<u64> {
        self.pending.get(key).map(|pending| pending.next_tick)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_passes_through_backoff_configuration_errors() {
        assert_eq!(
            RetryQueue::<u8, u8>::new(0, 10, 100).expect_err("zero first delay"),
            DeadlineBackoffConfigError::ZeroFirstDelay
        );
        assert_eq!(
            RetryQueue::<u8, u8>::new(10, 5, 100).expect_err("maximum below first"),
            DeadlineBackoffConfigError::MaximumBelowFirst
        );
    }

    #[test]
    fn schedule_returns_the_first_retry_tick() {
        let mut queue = RetryQueue::new(10, 100, 1_000).expect("valid config");
        assert_eq!(queue.schedule("a", 'x', 5), Ok(Some(15)));
        assert_eq!(queue.pending_count(), 1);
        assert_eq!(queue.next_tick_of(&"a"), Some(15));
        assert_eq!(queue.exhausted_count(), 0);
    }

    #[test]
    fn schedule_past_the_deadline_goes_straight_to_exhausted() {
        let mut queue = RetryQueue::new(10, 100, 50).expect("valid config");
        // First retry would land at 55, past the deadline at 50.
        assert_eq!(queue.schedule("a", 'x', 45), Ok(None));
        assert_eq!(queue.pending_count(), 0);
        assert_eq!(queue.exhausted_count(), 1);
        assert_eq!(queue.take_exhausted(), [("a", 'x')]);
        assert_eq!(queue.take_exhausted(), Vec::new());
        // A retry landing exactly on the deadline is still scheduled.
        assert_eq!(queue.schedule("b", 'y', 40), Ok(Some(50)));
    }

    #[test]
    fn duplicate_schedule_returns_key_and_item_unchanged() {
        let mut queue = RetryQueue::new(10, 100, 1_000).expect("valid config");
        assert_eq!(queue.schedule("a", 'x', 0), Ok(Some(10)));
        assert_eq!(queue.schedule("a", 'y', 0), Err(("a", 'y')));
        assert_eq!(queue.pending_count(), 1);
        assert_eq!(queue.due(10), [("a", &'x')]);
    }

    #[test]
    fn record_failure_doubles_each_items_delay_independently() {
        let mut queue = RetryQueue::new(10, 25, 1_000).expect("valid config");
        assert_eq!(queue.schedule("a", 'x', 0), Ok(Some(10)));
        assert_eq!(queue.schedule("b", 'y', 0), Ok(Some(10)));
        // Only "a" advances: 10 + 20 = 30, then capped at 25: 30 + 25 = 55.
        assert_eq!(
            queue.record_failure(&"a", 10),
            Some(FailureOutcome::RetryAt(30))
        );
        assert_eq!(
            queue.record_failure(&"a", 30),
            Some(FailureOutcome::RetryAt(55))
        );
        assert_eq!(queue.next_tick_of(&"b"), Some(10));
        assert_eq!(queue.record_failure(&"missing", 0), None);
    }

    #[test]
    fn record_failure_past_the_deadline_exhausts_the_item() {
        let mut queue = RetryQueue::new(10, 100, 25).expect("valid config");
        assert_eq!(queue.schedule("a", 'x', 0), Ok(Some(10)));
        // Next attempt would be 10 + 20 = 30, past the deadline at 25.
        assert_eq!(
            queue.record_failure(&"a", 10),
            Some(FailureOutcome::Exhausted)
        );
        assert_eq!(queue.pending_count(), 0);
        assert_eq!(queue.next_tick_of(&"a"), None);
        assert_eq!(queue.record_failure(&"a", 10), None);
        assert_eq!(queue.take_exhausted(), [("a", 'x')]);
    }

    #[test]
    fn due_orders_by_tick_then_insertion_and_skips_the_future() {
        let mut queue = RetryQueue::new(10, 100, 10_000).expect("valid config");
        assert_eq!(queue.schedule("late", 'l', 90), Ok(Some(100)));
        assert_eq!(queue.schedule("first", 'f', 0), Ok(Some(10)));
        assert_eq!(queue.schedule("also-first", 's', 0), Ok(Some(10)));
        assert_eq!(queue.due(9), Vec::new());
        assert_eq!(queue.due(10), [("first", &'f'), ("also-first", &'s')]);
        assert_eq!(
            queue.due(100),
            [("first", &'f'), ("also-first", &'s'), ("late", &'l')]
        );
        // Reading due items does not remove them.
        assert_eq!(queue.pending_count(), 3);
    }

    #[test]
    fn remove_returns_the_item_and_forgets_the_key() {
        let mut queue = RetryQueue::new(10, 100, 1_000).expect("valid config");
        assert_eq!(queue.schedule("a", 'x', 0), Ok(Some(10)));
        assert_eq!(queue.remove(&"a"), Some('x'));
        assert_eq!(queue.remove(&"a"), None);
        assert_eq!(queue.pending_count(), 0);
        // The same key may be scheduled again after removal.
        assert_eq!(queue.schedule("a", 'z', 0), Ok(Some(10)));
    }
}
