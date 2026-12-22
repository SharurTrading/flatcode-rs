//! Own one change-feed cursor per named subscriber.

use std::collections::HashMap;
use std::hash::Hash;

use crate::change_feed::ChangeFeed;
use crate::feed_projector::{FeedProjector, PollOutcome};

/// Keeps one [`FeedProjector`] per subscriber id over a shared [`ChangeFeed`].
///
/// Each subscriber advances independently: polling one subscriber never
/// moves another's cursor, and a lagged subscriber reports
/// [`PollOutcome::Lagged`] without applying anything, exactly as the
/// projector it owns does. The manager does not own the feed, so the
/// same feed must be passed to every call.
#[derive(Debug)]
pub struct SubscriptionManager<S: Eq + Hash + Clone> {
    projectors: HashMap<S, FeedProjector>,
}

impl<S: Eq + Hash + Clone> SubscriptionManager<S> {
    /// Creates a manager with no subscribers.
    #[must_use]
    pub fn new() -> Self {
        Self {
            projectors: HashMap::new(),
        }
    }

    /// Subscribes at the start of the feed, seeing every retained entry.
    ///
    /// The first poll may report lag when entries the new cursor has
    /// not read were already evicted; resync or use
    /// [`Self::subscribe_latest`] to skip retained history instead.
    ///
    /// # Errors
    /// Returns the id unchanged when it is already subscribed.
    pub fn subscribe(&mut self, id: S) -> Result<(), S> {
        if self.projectors.contains_key(&id) {
            return Err(id);
        }
        self.projectors.insert(id, FeedProjector::new());
        Ok(())
    }

    /// Subscribes at the feed's current end, seeing only future changes.
    ///
    /// The fresh cursor is advanced past every retained entry without
    /// applying them, which costs time proportional to the retained
    /// backlog once at subscribe time.
    ///
    /// # Errors
    /// Returns the id unchanged when it is already subscribed, without
    /// touching the existing cursor.
    pub fn subscribe_latest<T>(&mut self, id: S, feed: &ChangeFeed<T>) -> Result<(), S> {
        if self.projectors.contains_key(&id) {
            return Err(id);
        }
        let mut projector = FeedProjector::new();
        let mut skip = |_sequence: u64, _value: &T| {};
        if let PollOutcome::Lagged { .. } = projector.poll(feed, usize::MAX, &mut skip) {
            projector.resync(feed.oldest_sequence());
            let _second = projector.poll(feed, usize::MAX, &mut skip);
        }
        self.projectors.insert(id, projector);
        Ok(())
    }

    /// Applies up to `max_entries` unread entries for one subscriber.
    ///
    /// Returns `None` when `id` is not subscribed. Otherwise the
    /// outcome is exactly the subscriber's [`FeedProjector::poll`]
    /// outcome, including lag applying nothing.
    pub fn poll<T>(
        &mut self,
        id: &S,
        feed: &ChangeFeed<T>,
        max_entries: usize,
        apply: &mut impl FnMut(u64, &T),
    ) -> Option<PollOutcome> {
        self.projectors
            .get_mut(id)
            .map(|projector| projector.poll(feed, max_entries, apply))
    }

    /// Resets one subscriber's cursor to just before the feed's oldest
    /// retained entry, returning whether the subscriber exists.
    pub fn resync(&mut self, id: &S, feed_oldest_sequence: Option<u64>) -> bool {
        match self.projectors.get_mut(id) {
            Some(projector) => {
                projector.resync(feed_oldest_sequence);
                true
            }
            None => false,
        }
    }

    /// Removes a subscriber, returning whether it was subscribed.
    pub fn unsubscribe(&mut self, id: &S) -> bool {
        self.projectors.remove(id).is_some()
    }

    /// Returns one subscriber's last applied sequence, if subscribed.
    #[must_use]
    pub fn cursor_of(&self, id: &S) -> Option<u64> {
        self.projectors.get(id).map(|projector| projector.cursor())
    }

    /// Returns how many subscribers are currently tracked.
    #[must_use]
    pub fn subscriber_count(&self) -> usize {
        self.projectors.len()
    }
}

impl<S: Eq + Hash + Clone> Default for SubscriptionManager<S> {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn feed_with(values: &[i32]) -> ChangeFeed<i32> {
        let mut feed = ChangeFeed::new(16).expect("positive capacity");
        for value in values {
            feed.publish(*value);
        }
        feed
    }

    #[test]
    fn subscribe_sees_the_full_retained_history() {
        let feed = feed_with(&[10, 20, 30]);
        let mut manager = SubscriptionManager::new();
        assert_eq!(manager.subscribe("a"), Ok(()));
        let mut seen: Vec<(u64, i32)> = Vec::new();
        let outcome = manager.poll(&"a", &feed, 10, &mut |sequence, value| {
            seen.push((sequence, *value));
        });
        assert_eq!(outcome, Some(PollOutcome::Applied(3)));
        assert_eq!(seen, [(1, 10), (2, 20), (3, 30)]);
        assert_eq!(manager.cursor_of(&"a"), Some(3));
    }

    #[test]
    fn subscribe_latest_sees_only_future_changes() {
        let mut feed = feed_with(&[10, 20]);
        let mut manager = SubscriptionManager::new();
        assert_eq!(manager.subscribe_latest("a", &feed), Ok(()));
        assert_eq!(manager.cursor_of(&"a"), Some(2));
        let mut seen: Vec<i32> = Vec::new();
        assert_eq!(
            manager.poll(&"a", &feed, 10, &mut |_sequence, value| seen.push(*value)),
            Some(PollOutcome::Applied(0))
        );
        feed.publish(30);
        assert_eq!(
            manager.poll(&"a", &feed, 10, &mut |_sequence, value| seen.push(*value)),
            Some(PollOutcome::Applied(1))
        );
        assert_eq!(seen, [30]);
    }

    #[test]
    fn duplicate_subscribe_returns_the_id_and_keeps_the_cursor() {
        let feed = feed_with(&[10, 20]);
        let mut manager = SubscriptionManager::new();
        assert_eq!(manager.subscribe_latest("a", &feed), Ok(()));
        assert_eq!(manager.subscribe("a"), Err("a"));
        assert_eq!(manager.subscribe_latest("a", &feed), Err("a"));
        assert_eq!(manager.cursor_of(&"a"), Some(2));
        assert_eq!(manager.subscriber_count(), 1);
    }

    #[test]
    fn unknown_subscriber_polls_nothing_and_reports_none() {
        let feed = feed_with(&[10]);
        let mut manager = SubscriptionManager::<&str>::new();
        let mut applied = 0_usize;
        assert_eq!(
            manager.poll(&"ghost", &feed, 10, &mut |_sequence, _value| {
                applied = applied.saturating_add(1);
            }),
            None
        );
        assert_eq!(applied, 0);
        assert_eq!(manager.cursor_of(&"ghost"), None);
        assert!(!manager.resync(&"ghost", feed.oldest_sequence()));
    }

    #[test]
    fn subscribers_advance_independently() {
        let feed = feed_with(&[10, 20, 30]);
        let mut manager = SubscriptionManager::new();
        assert_eq!(manager.subscribe("a"), Ok(()));
        assert_eq!(manager.subscribe("b"), Ok(()));
        assert_eq!(
            manager.poll(&"a", &feed, 1, &mut |_sequence, _value| {}),
            Some(PollOutcome::Applied(1))
        );
        assert_eq!(manager.cursor_of(&"a"), Some(1));
        assert_eq!(manager.cursor_of(&"b"), Some(0));
        assert_eq!(
            manager.poll(&"b", &feed, 10, &mut |_sequence, _value| {}),
            Some(PollOutcome::Applied(3))
        );
        assert_eq!(manager.cursor_of(&"b"), Some(3));
        assert_eq!(manager.subscriber_count(), 2);
    }

    #[test]
    fn unsubscribe_removes_the_cursor_and_resubscribe_starts_over() {
        let feed = feed_with(&[10, 20]);
        let mut manager = SubscriptionManager::new();
        assert_eq!(manager.subscribe_latest("a", &feed), Ok(()));
        assert!(manager.unsubscribe(&"a"));
        assert!(!manager.unsubscribe(&"a"));
        assert_eq!(manager.cursor_of(&"a"), None);
        assert_eq!(manager.subscriber_count(), 0);
        assert_eq!(manager.subscribe("a"), Ok(()));
        assert_eq!(manager.cursor_of(&"a"), Some(0));
    }

    #[test]
    fn lagged_subscriber_recovers_through_resync() {
        let mut feed = ChangeFeed::new(2).expect("positive capacity");
        let mut manager = SubscriptionManager::new();
        assert_eq!(manager.subscribe("a"), Ok(()));
        feed.publish(10);
        feed.publish(20);
        feed.publish(30);
        // Sequence 1 was evicted before the subscriber read it.
        assert_eq!(
            manager.poll(&"a", &feed, 10, &mut |_sequence, _value| {}),
            Some(PollOutcome::Lagged {
                oldest_available: 2
            })
        );
        assert_eq!(manager.cursor_of(&"a"), Some(0));
        assert!(manager.resync(&"a", feed.oldest_sequence()));
        let mut seen: Vec<i32> = Vec::new();
        assert_eq!(
            manager.poll(&"a", &feed, 10, &mut |_sequence, value| seen.push(*value)),
            Some(PollOutcome::Applied(2))
        );
        assert_eq!(seen, [20, 30]);
    }

    #[test]
    fn subscribe_latest_skips_history_even_after_eviction() {
        let mut feed = ChangeFeed::new(2).expect("positive capacity");
        feed.publish(10);
        feed.publish(20);
        feed.publish(30);
        let mut manager = SubscriptionManager::new();
        assert_eq!(manager.subscribe_latest("a", &feed), Ok(()));
        assert_eq!(manager.cursor_of(&"a"), Some(3));
        let by_default = SubscriptionManager::<&str>::default();
        assert_eq!(by_default.subscriber_count(), 0);
    }
}
