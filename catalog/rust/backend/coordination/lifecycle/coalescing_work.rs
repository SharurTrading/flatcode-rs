//! Keep one active attempt and at most one superseding input per key.

use std::{
    collections::{BTreeMap, VecDeque},
    num::NonZeroUsize,
};

use crate::fence_counter::{Fence, FenceCounter};

#[derive(Debug)]
struct KeyState<V> {
    active: Option<Fence>,
    pending: Option<V>,
}

/// A dispatched coalesced input.
#[derive(Debug, PartialEq, Eq)]
pub struct CoalescedWork<K, V> {
    /// Work key.
    pub key: K,
    /// Correlated attempt generation.
    pub fence: Fence,
    /// Latest input at dispatch time.
    pub value: V,
}

/// A bounded set of keys with at most one active and one queued replacement.
///
/// New submissions for one active key coalesce to its latest pending input.
/// Ready keys are dispatched FIFO; an active key becomes ready only on completion.
#[derive(Debug)]
pub struct CoalescingWork<K, V> {
    keys: BTreeMap<K, KeyState<V>>,
    ready: VecDeque<K>,
    capacity: NonZeroUsize,
    fences: FenceCounter,
}

impl<K: Ord + Clone, V> CoalescingWork<K, V> {
    /// Bounds the number of distinct pending or active keys.
    #[must_use]
    pub fn new(capacity: NonZeroUsize) -> Self {
        Self {
            keys: BTreeMap::new(),
            ready: VecDeque::new(),
            capacity,
            fences: FenceCounter::default(),
        }
    }

    /// Submits the latest value, returning a replaced pending value if present.
    ///
    /// # Errors
    /// Returns the original key and value when distinct-key capacity is exhausted.
    pub fn submit(&mut self, key: K, value: V) -> Result<Option<V>, (K, V)> {
        if let Some(state) = self.keys.get_mut(&key) {
            return Ok(state.pending.replace(value));
        }
        if self.keys.len() == self.capacity.get() {
            return Err((key, value));
        }
        self.keys.insert(
            key.clone(),
            KeyState {
                active: None,
                pending: Some(value),
            },
        );
        self.ready.push_back(key);
        Ok(None)
    }

    /// Dispatches the oldest ready key with its latest submitted input.
    ///
    /// # Errors
    /// Returns an error on attempt generation exhaustion without removing work.
    pub fn dispatch(&mut self) -> Result<Option<CoalescedWork<K, V>>, CoalescingExhausted> {
        let Some(key) = self.ready.front() else {
            return Ok(None);
        };
        let fence = self.fences.issue().ok_or(CoalescingExhausted)?;
        let Some(state) = self.keys.get_mut(key) else {
            return Ok(None);
        };
        let Some(value) = state.pending.take() else {
            return Ok(None);
        };
        state.active = Some(fence);
        Ok(self
            .ready
            .pop_front()
            .map(|key| CoalescedWork { key, fence, value }))
    }

    /// Completes an attempt exactly once; a superseding value becomes ready.
    pub fn complete(&mut self, key: &K, fence: Fence) -> bool {
        let Some(state) = self.keys.get_mut(key) else {
            return false;
        };
        if state.active != Some(fence) {
            return false;
        }
        if state.pending.is_some() {
            state.active = None;
            self.ready.push_back(key.clone());
        } else {
            self.keys.remove(key);
        }
        true
    }
}

/// Attempt generations have been exhausted.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CoalescingExhausted;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dispatches_latest_pending_value_after_active_fence_completes() {
        let mut work = CoalescingWork::new(NonZeroUsize::new(2).expect("nonzero test input"));
        assert_eq!(work.submit("a", 1), Ok(None));
        let first = work
            .dispatch()
            .expect("fence is available")
            .expect("work is ready");
        assert_eq!(first.value, 1);
        assert_eq!(work.submit("a", 2), Ok(None));
        assert_eq!(work.submit("a", 3), Ok(Some(2)));
        assert_eq!(work.submit("b", 4), Ok(None));
        assert_eq!(work.submit("c", 5), Err(("c", 5)));
        let second = work
            .dispatch()
            .expect("fence is available")
            .expect("work is ready");
        assert_eq!((second.key, second.value), ("b", 4));
        assert_eq!(work.dispatch().expect("dispatch succeeds"), None);
        assert!(work.complete(&"a", first.fence));
        let third = work
            .dispatch()
            .expect("fence is available")
            .expect("work is ready");
        assert_eq!((third.key, third.value), ("a", 3));
        assert!(!work.complete(&"a", first.fence));
        assert!(work.complete(&"a", third.fence));
        assert!(work.complete(&"b", second.fence));
        assert_eq!(work.submit("c", 5), Ok(None));
    }
}
