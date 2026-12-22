//! Route items to per-shard bounded queues by rendezvous affinity.

use std::fmt;

use crate::bounded_queue::{BoundedQueue, QueueFull, ZeroCapacity};
use crate::shard_router::rendezvous_shard;

/// Invalid affinity dispatcher configuration.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AffinityConfigError {
    /// At least one shard hash is required.
    NoShards,
    /// Each shard queue must have positive capacity.
    ZeroQueueCapacity(ZeroCapacity),
}

impl fmt::Display for AffinityConfigError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoShards => formatter.write_str("at least one shard is required"),
            Self::ZeroQueueCapacity(error) => error.fmt(formatter),
        }
    }
}

impl std::error::Error for AffinityConfigError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::NoShards => None,
            Self::ZeroQueueCapacity(error) => Some(error),
        }
    }
}

/// One bounded queue per shard, filled by rendezvous (highest-random-
/// weight) hashing of caller-supplied key hashes.
///
/// The same key hash always lands on the same shard while the shard set
/// is fixed, so per-key FIFO order is the shard queue's order. Each
/// shard rejects independently at its own capacity, so one hot shard's
/// backpressure never blocks dispatch to the others.
#[derive(Debug)]
pub struct AffinityDispatcher<T> {
    shard_hashes: Vec<u64>,
    queues: Vec<BoundedQueue<T>>,
}

impl<T> AffinityDispatcher<T> {
    /// Creates one queue of `queue_capacity` items per shard hash.
    ///
    /// # Errors
    /// Returns `NoShards` when `shard_hashes` is empty, or
    /// `ZeroQueueCapacity` wrapping the queue error when
    /// `queue_capacity` is zero. Shards are validated first.
    pub fn new(shard_hashes: Vec<u64>, queue_capacity: usize) -> Result<Self, AffinityConfigError> {
        if shard_hashes.is_empty() {
            return Err(AffinityConfigError::NoShards);
        }
        let queues = shard_hashes
            .iter()
            .map(|_shard_hash| BoundedQueue::new(queue_capacity))
            .collect::<Result<Vec<BoundedQueue<T>>, ZeroCapacity>>()
            .map_err(AffinityConfigError::ZeroQueueCapacity)?;
        Ok(Self {
            shard_hashes,
            queues,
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
        // Construction guarantees a non-empty shard set, so selection always succeeds.
        let shard = rendezvous_shard(key_hash, &self.shard_hashes).unwrap_or(0);
        self.queues[shard].try_push(item).map(|()| shard)
    }

    /// Removes the oldest item queued on `shard`.
    ///
    /// Returns `None` when that shard's queue is empty or when `shard`
    /// is not a valid shard index.
    pub fn take(&mut self, shard: usize) -> Option<T> {
        self.queues.get_mut(shard).and_then(BoundedQueue::pop)
    }

    /// Returns how many items are queued on `shard`, or `None` for an
    /// invalid shard index.
    #[must_use]
    pub fn shard_len(&self, shard: usize) -> Option<usize> {
        self.queues.get(shard).map(BoundedQueue::len)
    }

    /// Returns how many shards items dispatch across.
    #[must_use]
    pub fn shard_count(&self) -> usize {
        self.queues.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Rendezvous scores for key 0 over shard hashes [0, 1, 2] pick shard 1,
    // as pinned by the shard router's own tests.
    #[test]
    fn rejects_missing_shards_and_zero_queue_capacity() {
        assert!(matches!(
            AffinityDispatcher::<i32>::new(Vec::new(), 4),
            Err(AffinityConfigError::NoShards)
        ));
        assert!(matches!(
            AffinityDispatcher::<i32>::new(vec![1], 0),
            Err(AffinityConfigError::ZeroQueueCapacity(ZeroCapacity))
        ));
        assert!(matches!(
            AffinityDispatcher::<i32>::new(Vec::new(), 0),
            Err(AffinityConfigError::NoShards)
        ));
    }

    #[test]
    fn dispatch_routes_to_the_rendezvous_shard() {
        let mut dispatcher =
            AffinityDispatcher::new(vec![0, 1, 2], 4).expect("valid configuration");
        assert_eq!(dispatcher.shard_count(), 3);
        assert_eq!(dispatcher.dispatch(0, "routed").expect("queue has room"), 1);
        assert_eq!(dispatcher.shard_len(1), Some(1));
        assert_eq!(dispatcher.shard_len(0), Some(0));
        assert_eq!(dispatcher.shard_len(2), Some(0));
        assert_eq!(dispatcher.take(1), Some("routed"));
        assert_eq!(dispatcher.take(1), None);
    }

    #[test]
    fn same_key_hash_keeps_fifo_order_on_one_shard() {
        let mut dispatcher =
            AffinityDispatcher::new(vec![0, 1, 2], 4).expect("valid configuration");
        let first = dispatcher.dispatch(7, "first").expect("queue has room");
        let second = dispatcher.dispatch(7, "second").expect("queue has room");
        assert_eq!(second, first);
        assert_eq!(dispatcher.shard_len(first), Some(2));
        assert_eq!(dispatcher.take(first), Some("first"));
        assert_eq!(dispatcher.take(first), Some("second"));
    }

    #[test]
    fn full_shard_returns_the_item_without_blocking_other_shards() {
        let mut dispatcher = AffinityDispatcher::new(vec![0, 1], 1).expect("valid configuration");
        let full_shard = dispatcher.dispatch(0, "kept").expect("queue has room");
        let rejected = dispatcher
            .dispatch(0, "returned")
            .expect_err("that shard queue is full");
        assert_eq!(rejected.into_item(), "returned");
        assert_eq!(dispatcher.shard_len(full_shard), Some(1));
        let other = usize::from(full_shard == 0);
        assert_eq!(dispatcher.shard_len(other), Some(0));
        assert_eq!(dispatcher.take(full_shard), Some("kept"));
        assert_eq!(
            dispatcher.dispatch(0, "returned").expect("room after take"),
            full_shard
        );
    }

    #[test]
    fn invalid_shard_index_takes_nothing_and_has_no_length() {
        let mut dispatcher = AffinityDispatcher::new(vec![9], 2).expect("valid configuration");
        dispatcher.dispatch(3, "only").expect("queue has room");
        assert_eq!(dispatcher.shard_len(1), None);
        assert_eq!(dispatcher.take(1), None);
        assert_eq!(dispatcher.take(usize::MAX), None);
        assert_eq!(dispatcher.shard_len(0), Some(1));
        assert_eq!(dispatcher.take(0), Some("only"));
    }

    #[test]
    fn single_shard_receives_every_key_hash() {
        let mut dispatcher = AffinityDispatcher::new(vec![123], 3).expect("valid configuration");
        assert_eq!(dispatcher.shard_count(), 1);
        for key_hash in [0_u64, 1, u64::MAX] {
            assert_eq!(
                dispatcher
                    .dispatch(key_hash, key_hash)
                    .expect("queue has room"),
                0
            );
        }
        assert_eq!(dispatcher.shard_len(0), Some(3));
        assert_eq!(dispatcher.take(0), Some(0));
        assert_eq!(dispatcher.take(0), Some(1));
        assert_eq!(dispatcher.take(0), Some(u64::MAX));
    }
}
