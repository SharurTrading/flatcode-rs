//! Round-robin work dispatch with exclusive in-flight ownership per key.

use std::{collections::BTreeMap, num::NonZeroUsize};

use crate::{
    fair_queue::{FairQueue, FairQueueError},
    fence_counter::{Fence, FenceCounter},
};

/// A dispatched item identified by its unique completion generation.
#[derive(Debug, PartialEq, Eq)]
pub struct FairDispatchItem<K, V> {
    /// Scheduling key reserved until completion.
    pub key: K,
    /// Unique attempt generation.
    pub fence: Fence,
    /// Work payload owned by the worker.
    pub value: V,
}

/// Tracks a bounded backlog and an independently bounded set of active keys.
#[derive(Debug)]
pub struct FairDispatch<K, V> {
    pending: FairQueue<K, V>,
    active: BTreeMap<K, Fence>,
    limit: NonZeroUsize,
    fences: FenceCounter,
}

impl<K: Ord + Clone, V> FairDispatch<K, V> {
    /// Creates a service scheduler with backlog and in-flight limits.
    #[must_use]
    pub fn new(backlog: NonZeroUsize, per_key: NonZeroUsize, parallelism: NonZeroUsize) -> Self {
        Self {
            pending: FairQueue::new(backlog, per_key),
            active: BTreeMap::new(),
            limit: parallelism,
            fences: FenceCounter::default(),
        }
    }

    /// Enqueues work behind any other queued work for the same key.
    ///
    /// # Errors
    /// Returns the rejected key/value on either queue bound.
    pub fn enqueue(&mut self, key: K, value: V) -> Result<(), FairQueueError<K, V>> {
        self.pending.try_push(key, value)
    }

    /// Dispatches the next eligible key, bypassing already active keys.
    ///
    /// # Errors
    /// Returns `ExhaustedFence` if new attempt generations cannot be issued.
    pub fn dispatch(&mut self) -> Result<Option<FairDispatchItem<K, V>>, ExhaustedFence> {
        if self.active.len() == self.limit.get()
            || !self
                .pending
                .has_matching(|key| !self.active.contains_key(key))
        {
            return Ok(None);
        }
        let fence = self.fences.issue().ok_or(ExhaustedFence)?;
        let Some((key, value)) = self
            .pending
            .pop_matching(|key| !self.active.contains_key(key))
        else {
            return Ok(None);
        };
        self.active.insert(key.clone(), fence);
        Ok(Some(FairDispatchItem { key, fence, value }))
    }

    /// Releases an active key only for its matching attempt generation.
    pub fn complete(&mut self, key: &K, fence: Fence) -> bool {
        if self.active.get(key) == Some(&fence) {
            self.active.remove(key);
            true
        } else {
            false
        }
    }

    /// Whether queued and in-flight work are both empty.
    #[must_use]
    pub fn is_idle(&self) -> bool {
        self.pending.is_empty() && self.active.is_empty()
    }
}

/// No later unique attempt generation can be issued.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExhaustedFence;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dispatches_keys_fairly_and_rejects_stale_completion_fences() {
        let mut scheduler = FairDispatch::new(
            NonZeroUsize::new(4).expect("nonzero test input"),
            NonZeroUsize::new(2).expect("nonzero test input"),
            NonZeroUsize::new(2).expect("nonzero test input"),
        );
        scheduler.enqueue("x", 1).expect("queue has space");
        scheduler.enqueue("x", 2).expect("queue has space");
        scheduler.enqueue("y", 3).expect("queue has space");
        let first = scheduler
            .dispatch()
            .expect("fence is available")
            .expect("work is ready");
        let second = scheduler
            .dispatch()
            .expect("fence is available")
            .expect("work is ready");
        assert_eq!((first.key, first.value), ("x", 1));
        assert_eq!((second.key, second.value), ("y", 3));
        assert_eq!(scheduler.dispatch().expect("dispatch succeeds"), None);
        assert!(scheduler.complete(&"y", second.fence));
        assert_eq!(scheduler.dispatch().expect("dispatch succeeds"), None);
        assert!(scheduler.complete(&"x", first.fence));
        let third = scheduler
            .dispatch()
            .expect("fence is available")
            .expect("work is ready");
        assert_eq!((third.key, third.value), ("x", 2));
        assert!(!scheduler.complete(&"x", first.fence));
        assert!(!scheduler.is_idle());
        assert!(scheduler.complete(&"x", third.fence));
        assert!(scheduler.is_idle());
    }
}
