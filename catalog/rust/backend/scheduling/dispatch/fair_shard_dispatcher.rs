//! Drain affinity shard queues round-robin so no shard drains ahead of the rest.

use crate::affinity_dispatcher::{AffinityConfigError, AffinityDispatcher};
use crate::bounded_queue::QueueFull;

/// An [`AffinityDispatcher`] drained in round-robin shard order.
///
/// Dispatch keeps the inner dispatcher's rendezvous routing and
/// per-shard backpressure. `take_next` remembers which shard it last
/// served and resumes scanning at the next shard, so a deep queue on
/// one shard cannot starve shallower queues on the others;
/// `take(shard)` still drains one named shard directly and does not
/// move the round-robin cursor.
#[derive(Debug)]
pub struct FairShardDispatcher<T> {
    inner: AffinityDispatcher<T>,
    next_shard: usize,
}

impl<T> FairShardDispatcher<T> {
    /// Creates one queue of `queue_capacity` items per shard hash.
    ///
    /// # Errors
    /// Returns `NoShards` when `shard_hashes` is empty, or
    /// `ZeroQueueCapacity` when `queue_capacity` is zero.
    pub fn new(shard_hashes: Vec<u64>, queue_capacity: usize) -> Result<Self, AffinityConfigError> {
        Ok(Self {
            inner: AffinityDispatcher::new(shard_hashes, queue_capacity)?,
            next_shard: 0,
        })
    }

    /// Routes `item` to the shard rendezvous hashing picks for `key_hash`.
    ///
    /// Returns the shard index the item was queued on.
    ///
    /// # Errors
    /// Returns the item inside [`QueueFull`] when that shard's queue is
    /// at capacity; other shards are unaffected.
    pub fn dispatch(&mut self, key_hash: u64, item: T) -> Result<usize, QueueFull<T>> {
        self.inner.dispatch(key_hash, item)
    }

    /// Removes the oldest item from the first non-empty shard at or
    /// after the round-robin cursor, wrapping around the shard set.
    ///
    /// The cursor moves to just past the shard that supplied the item,
    /// so consecutive calls rotate through the shards. Returns `None`
    /// without moving the cursor when every shard queue is empty.
    pub fn take_next(&mut self) -> Option<(usize, T)> {
        let shard_count = self.inner.shard_count();
        for offset in 0..shard_count {
            let shard = self
                .next_shard
                .saturating_add(offset)
                .checked_rem(shard_count)
                .unwrap_or(0);
            if let Some(item) = self.inner.take(shard) {
                self.next_shard = shard
                    .saturating_add(1)
                    .checked_rem(shard_count)
                    .unwrap_or(0);
                return Some((shard, item));
            }
        }
        None
    }

    /// Removes the oldest item queued on `shard`, ignoring the cursor.
    ///
    /// Returns `None` when that shard's queue is empty or when `shard`
    /// is not a valid shard index.
    pub fn take(&mut self, shard: usize) -> Option<T> {
        self.inner.take(shard)
    }

    /// Returns how many items are queued on `shard`, or `None` for an
    /// invalid shard index.
    #[must_use]
    pub fn shard_len(&self, shard: usize) -> Option<usize> {
        self.inner.shard_len(shard)
    }

    /// Returns how many shards items dispatch across.
    #[must_use]
    pub fn shard_count(&self) -> usize {
        self.inner.shard_count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Finds a key hash that rendezvous routing sends to `target` shard.
    fn hash_for_shard(target: usize) -> u64 {
        let mut probe = FairShardDispatcher::new(vec![0, 1, 2], 64).expect("valid configuration");
        for candidate in 0..10_000_u64 {
            let shard = probe.dispatch(candidate, candidate).expect("probe room");
            let _taken = probe.take(shard);
            if shard == target {
                return candidate;
            }
        }
        panic!("no key hash routes to shard {target}");
    }

    #[test]
    fn new_passes_through_inner_configuration_errors() {
        assert!(matches!(
            FairShardDispatcher::<i32>::new(Vec::new(), 4),
            Err(AffinityConfigError::NoShards)
        ));
        assert!(matches!(
            FairShardDispatcher::<i32>::new(vec![1], 0),
            Err(AffinityConfigError::ZeroQueueCapacity(_))
        ));
    }

    #[test]
    fn take_next_round_robins_across_three_uneven_shards() {
        let mut dispatcher =
            FairShardDispatcher::new(vec![0, 1, 2], 8).expect("valid configuration");
        let (h0, h1, h2) = (hash_for_shard(0), hash_for_shard(1), hash_for_shard(2));
        // Depths: shard 0 has three, shard 1 has one, shard 2 has two.
        dispatcher.dispatch(h0, "a0").expect("room");
        dispatcher.dispatch(h0, "a1").expect("room");
        dispatcher.dispatch(h0, "a2").expect("room");
        dispatcher.dispatch(h1, "b0").expect("room");
        dispatcher.dispatch(h2, "c0").expect("room");
        dispatcher.dispatch(h2, "c1").expect("room");

        assert_eq!(dispatcher.take_next(), Some((0, "a0")));
        assert_eq!(dispatcher.take_next(), Some((1, "b0")));
        assert_eq!(dispatcher.take_next(), Some((2, "c0")));
        // Shard 1 is empty now, so the scan continues to shard 2.
        assert_eq!(dispatcher.take_next(), Some((0, "a1")));
        assert_eq!(dispatcher.take_next(), Some((2, "c1")));
        assert_eq!(dispatcher.take_next(), Some((0, "a2")));
        assert_eq!(dispatcher.take_next(), None);
    }

    #[test]
    fn take_next_wraps_the_cursor_past_the_last_shard() {
        let mut dispatcher =
            FairShardDispatcher::new(vec![0, 1, 2], 8).expect("valid configuration");
        let (h0, h2) = (hash_for_shard(0), hash_for_shard(2));
        dispatcher.dispatch(h2, "late").expect("room");
        assert_eq!(dispatcher.take_next(), Some((2, "late")));
        // Cursor wrapped to 0, so a later shard-0 item is served first.
        dispatcher.dispatch(h2, "later").expect("room");
        dispatcher.dispatch(h0, "early").expect("room");
        assert_eq!(dispatcher.take_next(), Some((0, "early")));
        assert_eq!(dispatcher.take_next(), Some((2, "later")));
        assert_eq!(dispatcher.take_next(), None);
    }

    #[test]
    fn take_next_is_none_when_every_shard_is_empty() {
        let mut dispatcher =
            FairShardDispatcher::<i32>::new(vec![0, 1, 2], 4).expect("valid configuration");
        assert_eq!(dispatcher.take_next(), None);
        assert_eq!(dispatcher.take_next(), None);
        assert_eq!(dispatcher.shard_count(), 3);
    }

    #[test]
    fn take_drains_one_shard_without_moving_the_cursor() {
        let mut dispatcher =
            FairShardDispatcher::new(vec![0, 1, 2], 8).expect("valid configuration");
        let (h0, h1) = (hash_for_shard(0), hash_for_shard(1));
        dispatcher.dispatch(h0, "a").expect("room");
        dispatcher.dispatch(h1, "b").expect("room");
        assert_eq!(dispatcher.take(1), Some("b"));
        // Cursor still at 0, so shard 0 is scanned before shard 1.
        dispatcher.dispatch(h1, "b2").expect("room");
        assert_eq!(dispatcher.take_next(), Some((0, "a")));
        assert_eq!(dispatcher.take_next(), Some((1, "b2")));
        assert_eq!(dispatcher.take(usize::MAX), None);
        assert_eq!(dispatcher.shard_len(usize::MAX), None);
    }

    #[test]
    fn full_shard_still_returns_the_item_on_dispatch() {
        let mut dispatcher = FairShardDispatcher::new(vec![7], 1).expect("valid configuration");
        dispatcher.dispatch(1, "kept").expect("room");
        let rejected = dispatcher
            .dispatch(2, "returned")
            .expect_err("shard queue full");
        assert_eq!(rejected.into_item(), "returned");
        assert_eq!(dispatcher.shard_len(0), Some(1));
        assert_eq!(dispatcher.take_next(), Some((0, "kept")));
        assert_eq!(dispatcher.take_next(), None);
    }
}
