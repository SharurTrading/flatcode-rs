//! Consumer-group subscriptions over an event store's global order.

pub use crate::consumer_group::ConsumerGroup;
pub use crate::event_store::{EventStore, ExpectedVersion};
use std::hash::Hash;

/// Named members consuming an [`EventStore`] in global append order.
///
/// Positions are the store's 1-based global positions, and a member's
/// committed offset is the last position it has consumed, so joining
/// at position 0 starts before the first event. Polling reads from
/// `committed + 1` (the store's `read_all` start is inclusive) and
/// never advances anything: a member that crashes after polling but
/// before committing simply polls the same events again, which keeps
/// delivery at-least-once. Commits are monotonic per member, and the
/// group position trails the slowest member, because events below it
/// are the only ones every member has consumed.
///
/// ```
/// use app_components::event_subscription::{EventStore, EventSubscription, ExpectedVersion};
/// let mut store = EventStore::new();
/// store.append("orders", ExpectedVersion::Any, vec!["placed", "paid"])?;
/// let mut subscription = EventSubscription::new();
/// subscription.join("billing", 0);
/// let batch = subscription.poll_and_commit(&store, &"billing", 10);
/// assert_eq!(batch.len(), 2);
/// assert_eq!(subscription.group_position(), Some(2));
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug)]
pub struct EventSubscription<N: Eq + Hash + Clone> {
    group: ConsumerGroup<N>,
}

impl<N: Eq + Hash + Clone> Default for EventSubscription<N> {
    fn default() -> Self {
        Self::new()
    }
}

impl<N: Eq + Hash + Clone> EventSubscription<N> {
    /// Create a subscription with no members.
    #[must_use]
    pub fn new() -> Self {
        Self {
            group: ConsumerGroup::new(),
        }
    }

    /// Add `member` having consumed up to `from_position`.
    ///
    /// `from_position` is the last consumed global position, so 0
    /// starts at the first event. Rejoining replaces the stored
    /// position and returns the previous one.
    pub fn join(&mut self, member: N, from_position: u64) -> Option<u64> {
        self.group.join(member, from_position)
    }

    /// Read up to `max` events after `member`'s committed position.
    ///
    /// Returns `(position, stream, event)` triples in global order and
    /// commits nothing; an unknown member polls empty.
    #[must_use]
    pub fn poll<'a, Id, E>(
        &self,
        store: &'a EventStore<Id, E>,
        member: &N,
        max: usize,
    ) -> Vec<(u64, &'a Id, &'a E)>
    where
        Id: Eq + Hash + Clone,
    {
        let Some(committed) = self.group.committed_offset(member) else {
            return Vec::new();
        };
        store.read_all(committed.saturating_add(1), max)
    }

    /// Mark `member` as having consumed up to `up_to_position`.
    ///
    /// The position only moves forward; committing a lower position
    /// is ignored. Returns `false` for an unknown member.
    pub fn commit(&mut self, member: &N, up_to_position: u64) -> bool {
        self.group.commit(member, up_to_position)
    }

    /// Poll and then commit the last returned position, if any.
    ///
    /// An empty poll commits nothing, so the member's position stands.
    pub fn poll_and_commit<'a, Id, E>(
        &mut self,
        store: &'a EventStore<Id, E>,
        member: &N,
        max: usize,
    ) -> Vec<(u64, &'a Id, &'a E)>
    where
        Id: Eq + Hash + Clone,
    {
        let batch = self.poll(store, member, max);
        if let Some((position, _, _)) = batch.last() {
            self.commit(member, *position);
        }
        batch
    }

    /// Remove `member`, returning its committed position if present.
    pub fn leave(&mut self, member: &N) -> Option<u64> {
        self.group.leave(member)
    }

    /// Return `member`'s committed position, if it is subscribed.
    #[must_use]
    pub fn committed(&self, member: &N) -> Option<u64> {
        self.group.committed_offset(member)
    }

    /// Return the group position: the slowest member's committed
    /// position, or `None` when the group has no members.
    #[must_use]
    pub fn group_position(&self) -> Option<u64> {
        self.group.group_offset()
    }

    /// Return how many events `member` has not yet consumed, saturating
    /// at zero past the store's head; `None` for an unknown member.
    #[must_use]
    pub fn lag<Id, E>(&self, member: &N, store: &EventStore<Id, E>) -> Option<u64>
    where
        Id: Eq + Hash + Clone,
    {
        self.group.lag(member, store.total_events())
    }

    /// Return the number of subscribed members.
    #[must_use]
    pub fn member_count(&self) -> usize {
        self.group.len()
    }

    /// Borrow the underlying consumer group.
    #[must_use]
    pub const fn group(&self) -> &ConsumerGroup<N> {
        &self.group
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn poll_reads_from_the_start_without_committing() {
        let events = store();
        let mut subscription = EventSubscription::new();
        assert_eq!(subscription.join("m", 0), None);
        let batch = subscription.poll(&events, &"m", 10);
        assert_eq!(
            batch,
            [(1, &"a", &"a1"), (2, &"a", &"a2"), (3, &"b", &"b1")]
        );
        // Polling again repeats the batch: nothing was committed.
        assert_eq!(subscription.poll(&events, &"m", 10), batch);
        assert_eq!(subscription.committed(&"m"), Some(0));
    }

    #[test]
    fn commit_advances_the_next_poll_and_is_monotonic() {
        let events = store();
        let mut subscription = EventSubscription::new();
        subscription.join("m", 0);
        assert_eq!(subscription.poll(&events, &"m", 2).len(), 2);
        assert!(subscription.commit(&"m", 2));
        assert_eq!(subscription.poll(&events, &"m", 10), [(3, &"b", &"b1")]);
        assert!(subscription.commit(&"m", 1));
        assert_eq!(subscription.committed(&"m"), Some(2));
    }

    #[test]
    fn poll_and_commit_marks_the_last_returned_position() {
        let events = store();
        let mut subscription = EventSubscription::new();
        subscription.join("m", 0);
        let batch = subscription.poll_and_commit(&events, &"m", 2);
        assert_eq!(batch.len(), 2);
        assert_eq!(subscription.committed(&"m"), Some(2));
        let batch = subscription.poll_and_commit(&events, &"m", 10);
        assert_eq!(batch, [(3, &"b", &"b1")]);
        assert_eq!(subscription.poll_and_commit(&events, &"m", 10), []);
        assert_eq!(subscription.committed(&"m"), Some(3));
    }

    #[test]
    fn unknown_members_poll_empty_and_cannot_commit() {
        let events = store();
        let mut subscription = EventSubscription::new();
        assert_eq!(subscription.poll(&events, &"ghost", 10), []);
        assert!(!subscription.commit(&"ghost", 1));
        assert_eq!(subscription.lag(&"ghost", &events), None);
        assert_eq!(subscription.group_position(), None);
        assert_eq!(subscription.member_count(), 0);
    }

    #[test]
    fn group_position_trails_the_slowest_member() {
        let mut subscription = EventSubscription::new();
        subscription.join("fast", 0);
        subscription.join("slow", 0);
        assert_eq!(subscription.member_count(), 2);
        assert!(subscription.commit(&"fast", 3));
        assert_eq!(subscription.group_position(), Some(0));
        assert!(subscription.commit(&"slow", 2));
        assert_eq!(subscription.group_position(), Some(2));
        assert_eq!(subscription.leave(&"slow"), Some(2));
        assert_eq!(subscription.group_position(), Some(3));
    }

    #[test]
    fn lag_counts_unconsumed_events_against_the_store_head() {
        let events = store();
        let mut subscription = EventSubscription::default();
        subscription.join("m", 1);
        assert_eq!(subscription.lag(&"m", &events), Some(2));
        subscription.poll_and_commit(&events, &"m", 10);
        assert_eq!(subscription.lag(&"m", &events), Some(0));
        assert_eq!(subscription.group().len(), 1);
    }

    #[test]
    fn joining_mid_stream_resumes_after_that_position() {
        let events = store();
        let mut subscription = EventSubscription::new();
        subscription.join("m", 2);
        assert_eq!(subscription.poll(&events, &"m", 10), [(3, &"b", &"b1")]);
        assert_eq!(subscription.join("m", 0), Some(2));
        assert_eq!(subscription.poll(&events, &"m", 1), [(1, &"a", &"a1")]);
    }

    fn store() -> EventStore<&'static str, &'static str> {
        let mut store = EventStore::new();
        store
            .append("a", ExpectedVersion::Any, vec!["a1", "a2"])
            .expect("append stream a");
        store
            .append("b", ExpectedVersion::Any, vec!["b1"])
            .expect("append stream b");
        store
    }
}
