//! Exclusive expiring leases with fencing generations.

use std::{
    collections::BTreeMap,
    num::{NonZeroU64, NonZeroUsize},
};

use crate::fence_counter::{Fence, FenceCounter};

/// A lease valid strictly before its expiration timestamp.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Lease {
    /// Monotonic ownership generation.
    pub fence: Fence,
    /// Exclusive expiration timestamp.
    pub expires_at: u64,
}

/// Failed lease admission retains the key.
#[derive(Debug, PartialEq, Eq)]
pub enum LeaseRejected<K> {
    /// The key is currently leased.
    Held(K),
    /// The bounded table has no available entry.
    Full(K),
    /// The deadline could not be represented.
    TimeOverflow(K),
    /// The generation counter is exhausted.
    Exhausted(K),
}

/// A bounded in-memory lease table.
///
/// All times must come from one monotonically nondecreasing caller clock.
/// Expired entries may be reclaimed or swept. Renewals preserve the fence;
/// each fresh admission advances the shared fence source.
#[derive(Debug)]
pub struct LeaseTable<K> {
    table: BTreeMap<K, Lease>,
    capacity: NonZeroUsize,
    fences: FenceCounter,
}

impl<K: Ord> LeaseTable<K> {
    /// Creates an empty table after the last persisted generation.
    #[must_use]
    pub fn new(capacity: NonZeroUsize, last_generation: u64) -> Self {
        Self {
            table: BTreeMap::new(),
            capacity,
            fences: FenceCounter::after(last_generation),
        }
    }

    /// Returns the key's current unexpired lease.
    #[must_use]
    pub fn active(&self, key: &K, now: u64) -> Option<Lease> {
        self.table
            .get(key)
            .copied()
            .filter(|lease| now < lease.expires_at)
    }

    /// Removes all expired entries and returns their count.
    pub fn sweep(&mut self, now: u64) -> usize {
        let before = self.table.len();
        self.table.retain(|_, lease| now < lease.expires_at);
        before.saturating_sub(self.table.len())
    }

    /// Claims a key, expiring obsolete leases before checking capacity.
    ///
    /// # Errors
    /// Returns the original key if held, full or either numeric bound is exhausted.
    /// Expired leases are swept even when admission then fails at capacity.
    pub fn acquire(
        &mut self,
        key: K,
        now: u64,
        ttl: NonZeroU64,
    ) -> Result<Lease, LeaseRejected<K>> {
        if self.active(&key, now).is_some() {
            return Err(LeaseRejected::Held(key));
        }
        let Some(expires_at) = now.checked_add(ttl.get()) else {
            return Err(LeaseRejected::TimeOverflow(key));
        };
        self.sweep(now);
        if self.table.len() == self.capacity.get() {
            return Err(LeaseRejected::Full(key));
        }
        let Some(fence) = self.fences.issue() else {
            return Err(LeaseRejected::Exhausted(key));
        };
        let lease = Lease { fence, expires_at };
        self.table.insert(key, lease);
        Ok(lease)
    }

    /// Extends a still-active lease. Never shortens its current expiration.
    ///
    /// Returns none for stale, missing, expired, or unrepresentable renewal.
    pub fn renew(&mut self, key: &K, fence: Fence, now: u64, ttl: NonZeroU64) -> Option<Lease> {
        let expires_at = now.checked_add(ttl.get())?;
        let lease = self.table.get_mut(key)?;
        if lease.fence != fence || lease.expires_at <= now {
            return None;
        }
        lease.expires_at = lease.expires_at.max(expires_at);
        Some(*lease)
    }

    /// Releases a still-active matching lease. Stale releases change nothing.
    pub fn release(&mut self, key: &K, fence: Fence, now: u64) -> bool {
        if self
            .active(key, now)
            .is_some_and(|lease| lease.fence == fence)
        {
            self.table.remove(key);
            true
        } else {
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn expires_leases_and_rejects_stale_fences() {
        let ttl = NonZeroU64::new(5).expect("nonzero test input");
        let mut table = LeaseTable::new(NonZeroUsize::MIN, 0);
        let first = table.acquire("a", 10, ttl).expect("lease is available");
        assert_eq!(table.acquire("a", 14, ttl), Err(LeaseRejected::Held("a")));
        assert_eq!(table.acquire("b", 14, ttl), Err(LeaseRejected::Full("b")));
        assert_eq!(table.active(&"a", 15), None);
        let second = table.acquire("a", 15, ttl).expect("previous lease expired");
        assert!(second.fence > first.fence);
        assert!(!table.release(&"a", first.fence, 16));
        assert_eq!(table.renew(&"a", first.fence, 16, ttl), None);
        assert_eq!(
            table
                .renew(&"a", second.fence, 16, ttl)
                .expect("current fence permits renewal")
                .expires_at,
            21
        );
        assert!(table.release(&"a", second.fence, 20));
        assert_eq!(
            table.acquire("b", u64::MAX, ttl),
            Err(LeaseRejected::TimeOverflow("b"))
        );
    }

    #[test]
    fn rejects_lease_when_fence_counter_is_exhausted() {
        let ttl = NonZeroU64::new(5).expect("positive lease duration");
        let mut exhausted = LeaseTable::new(NonZeroUsize::MIN, u64::MAX);
        assert_eq!(
            exhausted.acquire("a", 0, ttl),
            Err(LeaseRejected::Exhausted("a"))
        );
    }
}
