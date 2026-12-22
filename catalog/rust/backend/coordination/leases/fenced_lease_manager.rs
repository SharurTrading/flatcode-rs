//! Lease management that pairs each live lease with its current fence token.

use std::num::{NonZeroU64, NonZeroUsize};

use crate::fence_counter::Fence;
use crate::lease_table::{Lease, LeaseRejected, LeaseTable};

/// Acquires, validates, renews and releases fenced leases over a [`LeaseTable`].
///
/// `LeaseTable` already owns a `FenceCounter` and issues the next fence on
/// every fresh admission, so this manager issues no second token: the token
/// to present is `lease.fence` from the returned [`Lease`]. The manager adds
/// the combined check callers otherwise repeat by hand — a token is valid
/// only while it is still the fence of the resource's unexpired lease.
#[derive(Debug)]
pub struct FencedLeaseManager<K> {
    table: LeaseTable<K>,
}

impl<K: Ord> FencedLeaseManager<K> {
    /// Creates an empty manager after the last persisted generation.
    #[must_use]
    pub fn new(capacity: NonZeroUsize, last_generation: u64) -> Self {
        Self {
            table: LeaseTable::new(capacity, last_generation),
        }
    }

    /// Acquires a lease, issuing its fence token as `lease.fence`.
    ///
    /// # Errors
    /// Returns the original key if the resource is held, the table is full,
    /// the deadline overflows, or the fence counter is exhausted.
    pub fn acquire(
        &mut self,
        resource: K,
        now: u64,
        ttl: NonZeroU64,
    ) -> Result<Lease, LeaseRejected<K>> {
        self.table.acquire(resource, now, ttl)
    }

    /// Returns whether `token` is the fence of the resource's live lease at `now`.
    ///
    /// A token from an expired, released or superseded lease never validates,
    /// even for the same resource.
    #[must_use]
    pub fn validate(&self, resource: &K, token: Fence, now: u64) -> bool {
        self.table
            .active(resource, now)
            .is_some_and(|lease| lease.fence == token)
    }

    /// Returns the resource's current unexpired lease, if any.
    #[must_use]
    pub fn active(&self, resource: &K, now: u64) -> Option<Lease> {
        self.table.active(resource, now)
    }

    /// Extends a live lease when `token` is its current fence.
    ///
    /// Returns the extended lease, which keeps the same fence, or `None`
    /// for a stale token, a missing or expired lease, or an unrepresentable
    /// new deadline.
    pub fn renew(
        &mut self,
        resource: &K,
        token: Fence,
        now: u64,
        ttl: NonZeroU64,
    ) -> Option<Lease> {
        self.table.renew(resource, token, now, ttl)
    }

    /// Releases the lease only when `token` is its current live fence.
    pub fn release(&mut self, resource: &K, token: Fence, now: u64) -> bool {
        self.table.release(resource, token, now)
    }

    /// Removes all expired leases and returns their count.
    pub fn sweep(&mut self, now: u64) -> usize {
        self.table.sweep(now)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ttl() -> NonZeroU64 {
        NonZeroU64::new(5).expect("nonzero test input")
    }

    fn manager() -> FencedLeaseManager<&'static str> {
        FencedLeaseManager::new(NonZeroUsize::new(2).expect("nonzero test input"), 0)
    }

    #[test]
    fn acquired_lease_validates_with_its_issued_token() {
        let mut manager = manager();
        let lease = manager
            .acquire("db", 10, ttl())
            .expect("lease is available");
        assert!(manager.validate(&"db", lease.fence, 14));
        assert_eq!(manager.active(&"db", 14), Some(lease));
        assert!(!manager.validate(&"other", lease.fence, 14));
    }

    #[test]
    fn expired_lease_no_longer_validates() {
        let mut manager = manager();
        let lease = manager
            .acquire("db", 10, ttl())
            .expect("lease is available");
        assert!(!manager.validate(&"db", lease.fence, 15));
        assert_eq!(manager.active(&"db", 15), None);
    }

    #[test]
    fn superseded_token_is_rejected_after_reacquire() {
        let mut manager = manager();
        let first = manager
            .acquire("db", 10, ttl())
            .expect("lease is available");
        let second = manager
            .acquire("db", 15, ttl())
            .expect("previous lease expired");
        assert!(second.fence > first.fence);
        assert!(!manager.validate(&"db", first.fence, 16));
        assert!(manager.validate(&"db", second.fence, 16));
        assert!(!manager.release(&"db", first.fence, 16));
        assert!(manager.validate(&"db", second.fence, 16));
    }

    #[test]
    fn release_with_current_token_frees_the_resource() {
        let mut manager = manager();
        let lease = manager
            .acquire("db", 10, ttl())
            .expect("lease is available");
        assert!(manager.release(&"db", lease.fence, 11));
        assert!(!manager.validate(&"db", lease.fence, 11));
        let next = manager
            .acquire("db", 11, ttl())
            .expect("resource was freed");
        assert!(next.fence > lease.fence);
    }

    #[test]
    fn renew_preserves_the_token_and_extends_validity() {
        let mut manager = manager();
        let lease = manager
            .acquire("db", 10, ttl())
            .expect("lease is available");
        let renewed = manager
            .renew(&"db", lease.fence, 14, ttl())
            .expect("current token permits renewal");
        assert_eq!(renewed.fence, lease.fence);
        assert_eq!(renewed.expires_at, 19);
        assert!(manager.validate(&"db", lease.fence, 18));
        assert_eq!(manager.renew(&"db", lease.fence, 19, ttl()), None);
    }

    #[test]
    fn held_resource_rejection_passes_through_with_the_key() {
        let mut manager = manager();
        manager
            .acquire("db", 10, ttl())
            .expect("lease is available");
        assert_eq!(
            manager.acquire("db", 11, ttl()),
            Err(LeaseRejected::Held("db"))
        );
        assert_eq!(manager.sweep(15), 1);
        assert_eq!(manager.sweep(15), 0);
    }
}
