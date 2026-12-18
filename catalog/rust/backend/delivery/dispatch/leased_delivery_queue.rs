//! Bounded in-memory delivery retries with lease-based acknowledgement.

use crate::{
    attempt_budget::AttemptBudget,
    fence_counter::{Fence, FenceCounter},
    lease_table::{Lease, LeaseRejected, LeaseTable},
};
use std::{
    collections::BTreeMap,
    num::{NonZeroU64, NonZeroUsize},
};

#[derive(Debug)]
struct DeliveryEntry<T> {
    value: T,
    due: u64,
    attempts: AttemptBudget,
}

/// An admitted attempt, borrowing the payload retained for retry.
#[derive(Debug, PartialEq, Eq)]
pub struct DeliveryClaim<'a, T> {
    /// Stable message identifier.
    pub id: Fence,
    /// Exclusive, expiring attempt lease.
    pub lease: Lease,
    /// One-based delivery attempt number.
    pub attempt: NonZeroU64,
    /// Borrowed payload still owned by the queue.
    pub value: &'a T,
}

/// Payload whose allotted attempts expired or were rejected.
#[derive(Debug, PartialEq, Eq)]
pub struct ExhaustedDelivery<T> {
    /// Stable identifier of the undelivered message.
    pub id: Fence,
    /// Original undelivered payload.
    pub value: T,
    /// Count of admitted attempts.
    pub attempts: u64,
}

/// Bounded at-least-once dispatch with leases and explicit abandoned deliveries.
///
/// Uses one caller-provided nondecreasing clock. On timeout a message becomes
/// claimable again unless its attempts are exhausted. Stale acknowledgements
/// cannot remove a newer attempt. External recipients must tolerate duplicates;
/// durability and persistence are independent caller obligations.
#[derive(Debug)]
pub struct LeasedDeliveryQueue<T> {
    entries: BTreeMap<Fence, DeliveryEntry<T>>,
    leases: LeaseTable<Fence>,
    ids: FenceCounter,
    capacity: NonZeroUsize,
    maximum_attempts: NonZeroU64,
}

impl<T> LeasedDeliveryQueue<T> {
    /// Creates an empty delivery queue with bounded outstanding messages and attempts.
    #[must_use]
    pub fn new(capacity: NonZeroUsize, maximum_attempts: NonZeroU64) -> Self {
        Self {
            entries: BTreeMap::new(),
            leases: LeaseTable::new(capacity, 0),
            ids: FenceCounter::default(),
            capacity,
            maximum_attempts,
        }
    }

    /// Enqueues a message to become eligible at the supplied timestamp.
    ///
    /// # Errors
    /// Returns the original payload when full or identifiers are exhausted.
    pub fn enqueue(&mut self, due: u64, value: T) -> Result<Fence, T> {
        if self.entries.len() == self.capacity.get() {
            return Err(value);
        }
        let Some(id) = self.ids.issue() else {
            return Err(value);
        };
        self.entries.insert(
            id,
            DeliveryEntry {
                value,
                due,
                attempts: AttemptBudget::new(self.maximum_attempts),
            },
        );
        Ok(id)
    }

    /// Claims the earliest due eligible message, breaking ties by message ID.
    ///
    /// # Errors
    /// Returns a lease-admission failure without consuming a delivery attempt.
    pub fn claim(
        &mut self,
        now: u64,
        ttl: NonZeroU64,
    ) -> Result<Option<DeliveryClaim<'_, T>>, LeaseRejected<Fence>> {
        let Some(id) = self
            .entries
            .iter()
            .filter(|(id, entry)| {
                entry.due <= now
                    && !entry.attempts.exhausted()
                    && self.leases.active(id, now).is_none()
            })
            .min_by_key(|(id, entry)| (entry.due, **id))
            .map(|(id, _)| *id)
        else {
            return Ok(None);
        };
        let lease = self.leases.acquire(id, now, ttl)?;
        let Some(entry) = self.entries.get_mut(&id) else {
            return Ok(None);
        };
        let Some(attempt) = entry.attempts.begin() else {
            return Ok(None);
        };
        Ok(Some(DeliveryClaim {
            id,
            lease,
            attempt,
            value: &entry.value,
        }))
    }

    /// Removes a successfully acknowledged message only for its live attempt.
    pub fn acknowledge(&mut self, id: Fence, fence: Fence, now: u64) -> Option<T> {
        if !self.leases.release(&id, fence, now) {
            return None;
        }
        self.entries.remove(&id).map(|entry| entry.value)
    }

    /// Releases a failed live attempt and schedules a new eligible timestamp.
    ///
    /// The final failed attempt is collected using `take_exhausted`.
    pub fn retry(&mut self, id: Fence, fence: Fence, now: u64, next_due: u64) -> bool {
        if !self.leases.release(&id, fence, now) {
            return false;
        }
        let Some(entry) = self.entries.get_mut(&id) else {
            return false;
        };
        entry.due = next_due;
        true
    }

    /// Retrieves one message with no attempts left and no live claim.
    pub fn take_exhausted(&mut self, now: u64) -> Option<ExhaustedDelivery<T>> {
        self.leases.sweep(now);
        let id = self
            .entries
            .iter()
            .find(|(id, entry)| entry.attempts.exhausted() && self.leases.active(id, now).is_none())
            .map(|(id, _)| *id)?;
        let entry = self.entries.remove(&id)?;
        Some(ExhaustedDelivery {
            id,
            value: entry.value,
            attempts: entry.attempts.used(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retries_at_due_time_and_rejects_stale_acknowledgments() {
        let ttl = NonZeroU64::new(5).expect("nonzero test input");
        let mut queue = LeasedDeliveryQueue::new(
            NonZeroUsize::new(2).expect("nonzero test input"),
            NonZeroU64::new(2).expect("nonzero test input"),
        );
        let acknowledged_id = queue.enqueue(2, "acknowledged").expect("queue has space");
        let retried_id = queue.enqueue(1, "retried").expect("queue has space");
        assert_eq!(queue.enqueue(0, "extra"), Err("extra"));
        assert_eq!(
            queue
                .claim(0, ttl)
                .expect("claim has a valid lease duration"),
            None
        );
        let claim = queue
            .claim(2, ttl)
            .expect("lease can be issued")
            .expect("delivery is ready");
        assert_eq!(
            (claim.id, *claim.value, claim.attempt.get()),
            (retried_id, "retried", 1)
        );
        let old = claim.lease.fence;
        assert!(queue.retry(retried_id, old, 3, 10));
        let claim = queue
            .claim(3, ttl)
            .expect("lease can be issued")
            .expect("delivery is ready");
        assert_eq!(claim.id, acknowledged_id);
        let fence = claim.lease.fence;
        assert_eq!(
            queue.acknowledge(acknowledged_id, fence, 4),
            Some("acknowledged")
        );
        assert_eq!(
            queue
                .claim(9, ttl)
                .expect("claim has a valid lease duration"),
            None
        );
        let claim = queue
            .claim(10, ttl)
            .expect("lease can be issued")
            .expect("delivery is ready");
        assert_eq!(claim.attempt.get(), 2);
        let new = claim.lease.fence;
        assert_eq!(queue.acknowledge(retried_id, old, 11), None);
        assert_eq!(queue.take_exhausted(14), None);
        assert_eq!(queue.acknowledge(retried_id, new, 15), None);
        assert_eq!(
            queue.take_exhausted(15),
            Some(ExhaustedDelivery {
                id: retried_id,
                value: "retried",
                attempts: 2
            })
        );
        assert!(queue.enqueue(16, "replacement").is_ok());
    }

    #[test]
    fn expired_claim_can_be_reclaimed_with_a_new_fence() {
        let ttl = NonZeroU64::new(5).expect("positive lease duration");
        let mut queue = LeasedDeliveryQueue::new(
            NonZeroUsize::new(2).expect("positive capacity"),
            NonZeroU64::new(2).expect("positive attempt limit"),
        );
        let reclaimed_id = queue.enqueue(16, "reclaimed").expect("queue has space");
        let first = queue
            .claim(16, ttl)
            .expect("lease can be issued")
            .expect("delivery is ready")
            .lease
            .fence;
        let second = queue
            .claim(21, ttl)
            .expect("lease can be issued")
            .expect("delivery is ready")
            .lease
            .fence;
        assert!(second > first);
        assert_eq!(queue.acknowledge(reclaimed_id, first, 21), None);
        assert_eq!(
            queue.acknowledge(reclaimed_id, second, 21),
            Some("reclaimed")
        );
    }
}
