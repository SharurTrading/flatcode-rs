//! Run a message handler at most once per identity inside a dedup window.

use std::num::{NonZeroU64, NonZeroUsize};

use crate::delivery_dedup_window::{DedupError, DeliveryDedupWindow};

/// Outcome of one [`DeduplicatingSubscriber::on_message`] call.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SubscriberOutcome {
    /// The identity was new in the window and the handler ran.
    Delivered,
    /// The identity was already live in the window; the handler did not run.
    Duplicate,
}

/// Gates a handler behind a [`DeliveryDedupWindow`] of completed identities.
///
/// The window's `record` result decides delivery: a newly retained marker
/// runs the handler once and reports [`SubscriberOutcome::Delivered`], a
/// live duplicate marker reports [`SubscriberOutcome::Duplicate`] without
/// running it, and a full window or backward clock surfaces the window's
/// [`DedupError`] with the identity handed back. Markers keep their
/// original expiry, so a redelivery after the lifetime delivers again.
///
/// ```
/// use app_components::deduplicating_subscriber::{DeduplicatingSubscriber, SubscriberOutcome};
/// use std::num::{NonZeroU64, NonZeroUsize};
/// let mut subscriber = DeduplicatingSubscriber::new(
///     NonZeroUsize::new(8).ok_or("positive capacity")?,
///     NonZeroU64::new(60).ok_or("positive lifetime")?,
/// );
/// let mut handled = 0_u32;
/// let outcome = subscriber.on_message("m-1", 10, || handled = handled.saturating_add(1)).map_err(|_| "rejected")?;
/// assert_eq!(outcome, SubscriberOutcome::Delivered);
/// let outcome = subscriber.on_message("m-1", 11, || handled = handled.saturating_add(1)).map_err(|_| "rejected")?;
/// assert_eq!(outcome, SubscriberOutcome::Duplicate);
/// assert_eq!(handled, 1);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug)]
pub struct DeduplicatingSubscriber<K: Ord> {
    window: DeliveryDedupWindow<K>,
}

impl<K: Ord> DeduplicatingSubscriber<K> {
    /// Creates a subscriber over a fresh window of `capacity` live markers,
    /// each retained for `lifetime` ticks from its first delivery.
    #[must_use]
    pub fn new(capacity: NonZeroUsize, lifetime: NonZeroU64) -> Self {
        Self {
            window: DeliveryDedupWindow::new(capacity, lifetime),
        }
    }

    /// Runs `handler` only when `message_id` is new to the window at `now`.
    ///
    /// # Errors
    /// Returns the window's [`DedupError`], carrying `message_id`, when the
    /// clock moved backwards or the window holds only unexpired markers at
    /// capacity. The handler does not run in either case.
    pub fn on_message(
        &mut self,
        message_id: K,
        now: u64,
        handler: impl FnOnce(),
    ) -> Result<SubscriberOutcome, DedupError<K>> {
        let is_new = self.window.record(message_id, now)?;
        if is_new {
            handler();
            Ok(SubscriberOutcome::Delivered)
        } else {
            Ok(SubscriberOutcome::Duplicate)
        }
    }

    /// Returns whether `message_id` has a live marker at `now`.
    #[must_use]
    pub fn already_delivered(&self, message_id: &K, now: u64) -> bool {
        self.window.contains(message_id, now)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn first_delivery_runs_handler_duplicate_does_not() {
        let mut subscriber = subscriber(4, 10);
        let mut handled = 0_u32;
        let first = subscriber.on_message("m-1", 5, || handled = handled.saturating_add(1));
        assert_eq!(first, Ok(SubscriberOutcome::Delivered));
        let again = subscriber.on_message("m-1", 6, || handled = handled.saturating_add(1));
        assert_eq!(again, Ok(SubscriberOutcome::Duplicate));
        assert_eq!(handled, 1);
        assert!(subscriber.already_delivered(&"m-1", 6));
        assert!(!subscriber.already_delivered(&"m-2", 6));
    }

    fn subscriber(capacity: usize, lifetime: u64) -> DeduplicatingSubscriber<&'static str> {
        DeduplicatingSubscriber::new(
            NonZeroUsize::new(capacity).expect("positive capacity"),
            NonZeroU64::new(lifetime).expect("positive lifetime"),
        )
    }

    #[test]
    fn distinct_identities_each_deliver_once() {
        let mut gate = subscriber(4, 10);
        let mut seen: Vec<&str> = Vec::new();
        for id in ["a", "b", "a", "c", "b"] {
            let outcome = gate
                .on_message(id, 1, || seen.push(id))
                .expect("window accepts");
            let expected = if seen.contains(&id) && outcome == SubscriberOutcome::Duplicate {
                SubscriberOutcome::Duplicate
            } else {
                outcome
            };
            assert_eq!(outcome, expected);
        }
        assert_eq!(seen, ["a", "b", "c"]);
    }

    #[test]
    fn redelivery_after_lifetime_expires_delivers_again() {
        let mut gate = subscriber(2, 3);
        let mut handled = 0_u32;
        assert_eq!(
            gate.on_message("m", 10, || handled = handled.saturating_add(1)),
            Ok(SubscriberOutcome::Delivered)
        );
        assert_eq!(
            gate.on_message("m", 12, || handled = handled.saturating_add(1)),
            Ok(SubscriberOutcome::Duplicate)
        );
        assert_eq!(
            gate.on_message("m", 13, || handled = handled.saturating_add(1)),
            Ok(SubscriberOutcome::Delivered)
        );
        assert_eq!(handled, 2);
    }

    #[test]
    fn full_window_rejects_without_running_the_handler() {
        let mut gate = subscriber(1, 100);
        let mut handled = 0_u32;
        assert_eq!(
            gate.on_message("a", 0, || handled = handled.saturating_add(1)),
            Ok(SubscriberOutcome::Delivered)
        );
        assert_eq!(
            gate.on_message("b", 0, || handled = handled.saturating_add(1)),
            Err(DedupError::Full("b"))
        );
        assert_eq!(handled, 1);
        assert!(!gate.already_delivered(&"b", 0));
    }

    #[test]
    fn backward_clock_rejects_without_running_the_handler() {
        let mut gate = subscriber(2, 100);
        let mut handled = 0_u32;
        assert_eq!(
            gate.on_message("a", 50, || handled = handled.saturating_add(1)),
            Ok(SubscriberOutcome::Delivered)
        );
        assert_eq!(
            gate.on_message("b", 49, || handled = handled.saturating_add(1)),
            Err(DedupError::BackwardClock("b"))
        );
        assert_eq!(handled, 1);
        assert!(gate.already_delivered(&"a", 50));
    }

    #[test]
    fn duplicate_does_not_extend_the_original_expiry() {
        let mut gate = subscriber(2, 2);
        let mut handled = 0_u32;
        assert_eq!(
            gate.on_message("m", 5, || handled = handled.saturating_add(1)),
            Ok(SubscriberOutcome::Delivered)
        );
        assert_eq!(
            gate.on_message("m", 6, || handled = handled.saturating_add(1)),
            Ok(SubscriberOutcome::Duplicate)
        );
        assert!(!gate.already_delivered(&"m", 7));
        assert_eq!(
            gate.on_message("m", 7, || handled = handled.saturating_add(1)),
            Ok(SubscriberOutcome::Delivered)
        );
        assert_eq!(handled, 2);
    }
}
