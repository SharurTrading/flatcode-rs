//! Leased outbox relay with bounded attempts and dead-letter handoff.

use std::fmt;
use std::hash::Hash;

/// A relay must allow at least one delivery attempt.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ZeroMaxAttempts;

impl fmt::Display for ZeroMaxAttempts {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("max attempts must be positive")
    }
}

impl std::error::Error for ZeroMaxAttempts {}

/// Outcome of negatively acknowledging a relay entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NackOutcome {
    /// No pending entry has that id; nothing changed.
    Unknown,
    /// The lease was cleared and the entry awaits another attempt.
    RetryPending,
    /// The entry reached the attempt limit and moved to the dead list.
    MovedToDead,
}

/// One queued payload and its delivery bookkeeping.
#[derive(Debug)]
struct RelayEntry<K, T> {
    id: K,
    payload: T,
    attempts: usize,
    lease_until: Option<u64>,
}

/// An in-memory outbox that leases entries in enqueue order.
///
/// Each lease counts as one attempt. Only an explicit `nack` at the
/// attempt limit moves an entry to the dead list; lease expiry alone
/// merely makes the entry leasable again.
#[derive(Debug)]
pub struct OutboxRelay<K: Eq + Hash + Clone, T> {
    max_attempts: usize,
    pending: Vec<RelayEntry<K, T>>,
    dead: Vec<(K, T)>,
}

impl<K: Eq + Hash + Clone, T> OutboxRelay<K, T> {
    /// Creates an empty relay with a positive per-entry attempt limit.
    ///
    /// # Errors
    /// Returns an error if `max_attempts` is zero.
    pub fn new(max_attempts: usize) -> Result<Self, ZeroMaxAttempts> {
        if max_attempts == 0 {
            return Err(ZeroMaxAttempts);
        }
        Ok(Self {
            max_attempts,
            pending: Vec::new(),
            dead: Vec::new(),
        })
    }

    /// Queues a payload under a unique pending id.
    ///
    /// Ids of entries already on the dead list do not block enqueueing.
    ///
    /// # Errors
    /// Returns the id and payload unchanged if the id is already pending.
    pub fn enqueue(&mut self, id: K, payload: T) -> Result<(), (K, T)> {
        if self.pending.iter().any(|entry| entry.id == id) {
            return Err((id, payload));
        }
        self.pending.push(RelayEntry {
            id,
            payload,
            attempts: 0,
            lease_until: None,
        });
        Ok(())
    }

    /// Leases up to `max` available entries in enqueue order.
    ///
    /// An entry is available when it holds no lease or its lease expiry
    /// tick has been reached. Each leased entry records one more attempt
    /// and stays leased until `now_tick + lease_ticks`, saturating.
    /// Expiry alone never moves an entry to the dead list.
    pub fn lease_batch(&mut self, max: usize, now_tick: u64, lease_ticks: u64) -> Vec<(K, &T)> {
        let lease_until = now_tick.saturating_add(lease_ticks);
        let mut leased: Vec<usize> = Vec::new();
        for (index, entry) in self.pending.iter_mut().enumerate() {
            if leased.len() == max {
                break;
            }
            let available = entry.lease_until.is_none_or(|until| now_tick >= until);
            if available {
                entry.lease_until = Some(lease_until);
                entry.attempts = entry.attempts.saturating_add(1);
                leased.push(index);
            }
        }
        leased
            .iter()
            .map(|&index| {
                let entry = &self.pending[index];
                (entry.id.clone(), &entry.payload)
            })
            .collect()
    }

    /// Removes a pending entry as delivered, returning its payload.
    pub fn ack(&mut self, id: &K) -> Option<T> {
        let index = self.pending.iter().position(|entry| &entry.id == id)?;
        Some(self.pending.remove(index).payload)
    }

    /// Reports a failed delivery for a pending entry.
    ///
    /// The lease is cleared so the entry can be leased again, unless its
    /// attempt count has reached the limit, in which case its payload
    /// moves to the dead list.
    pub fn nack(&mut self, id: &K) -> NackOutcome {
        let Some(index) = self.pending.iter().position(|entry| &entry.id == id) else {
            return NackOutcome::Unknown;
        };
        if self.pending[index].attempts >= self.max_attempts {
            let entry = self.pending.remove(index);
            self.dead.push((entry.id, entry.payload));
            NackOutcome::MovedToDead
        } else {
            self.pending[index].lease_until = None;
            NackOutcome::RetryPending
        }
    }

    /// Drains the dead list, returning entries in the order they died.
    pub fn take_dead(&mut self) -> Vec<(K, T)> {
        std::mem::take(&mut self.dead)
    }

    /// Returns how many entries sit on the dead list.
    #[must_use]
    pub fn dead_count(&self) -> usize {
        self.dead.len()
    }

    /// Returns how many entries are still pending delivery.
    #[must_use]
    pub fn pending_count(&self) -> usize {
        self.pending.len()
    }

    /// Returns the attempt count of a pending entry, if it exists.
    #[must_use]
    pub fn attempts(&self, id: &K) -> Option<usize> {
        self.pending
            .iter()
            .find(|entry| &entry.id == id)
            .map(|entry| entry.attempts)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn relay_with(max_attempts: usize, ids: &[&str]) -> OutboxRelay<String, String> {
        let mut relay = OutboxRelay::new(max_attempts).expect("positive maximum");
        for id in ids {
            relay
                .enqueue((*id).to_owned(), format!("payload-{id}"))
                .expect("fresh id enqueues");
        }
        relay
    }

    fn leased_ids<'a>(batch: &'a [(String, &String)]) -> Vec<&'a str> {
        batch.iter().map(|(id, _)| id.as_str()).collect()
    }

    #[test]
    fn rejects_zero_max_attempts() {
        assert!(matches!(
            OutboxRelay::<String, String>::new(0),
            Err(ZeroMaxAttempts)
        ));
    }

    #[test]
    fn duplicate_enqueue_returns_id_and_payload_unchanged() {
        let mut relay = relay_with(2, &["a"]);
        assert_eq!(
            relay.enqueue("a".to_owned(), "other".to_owned()),
            Err(("a".to_owned(), "other".to_owned()))
        );
        assert_eq!(relay.pending_count(), 1);
        let batch = relay.lease_batch(10, 0, 5);
        assert_eq!(leased_ids(&batch), vec!["a"]);
        assert_eq!(batch[0].1, "payload-a");
    }

    #[test]
    fn leases_in_enqueue_order_and_counts_attempts() {
        let mut relay = relay_with(3, &["a", "b", "c"]);
        let batch = relay.lease_batch(2, 0, 10);
        assert_eq!(leased_ids(&batch), vec!["a", "b"]);
        assert_eq!(relay.attempts(&"a".to_owned()), Some(1));
        assert_eq!(relay.attempts(&"b".to_owned()), Some(1));
        assert_eq!(relay.attempts(&"c".to_owned()), Some(0));
        let batch = relay.lease_batch(10, 5, 10);
        assert_eq!(leased_ids(&batch), vec!["c"]);
        assert_eq!(relay.attempts(&"c".to_owned()), Some(1));
    }

    #[test]
    fn zero_batch_leases_nothing() {
        let mut relay = relay_with(3, &["a"]);
        assert_eq!(relay.lease_batch(0, 0, 10).len(), 0);
        assert_eq!(relay.attempts(&"a".to_owned()), Some(0));
    }

    #[test]
    fn expired_lease_can_be_released_without_dying() {
        let mut relay = relay_with(2, &["a"]);
        assert_eq!(leased_ids(&relay.lease_batch(1, 0, 10)), vec!["a"]);
        assert_eq!(relay.lease_batch(1, 9, 10).len(), 0);
        assert_eq!(leased_ids(&relay.lease_batch(1, 10, 10)), vec!["a"]);
        assert_eq!(relay.attempts(&"a".to_owned()), Some(2));
        assert_eq!(relay.dead_count(), 0);
        assert_eq!(relay.pending_count(), 1);
    }

    #[test]
    fn ack_removes_entry_and_unknown_ack_returns_none() {
        let mut relay = relay_with(2, &["a", "b"]);
        assert_eq!(relay.ack(&"missing".to_owned()), None);
        assert_eq!(relay.pending_count(), 2);
        assert_eq!(relay.ack(&"a".to_owned()), Some("payload-a".to_owned()));
        assert_eq!(relay.pending_count(), 1);
        assert_eq!(relay.attempts(&"a".to_owned()), None);
        assert_eq!(relay.ack(&"a".to_owned()), None);
    }

    #[test]
    fn nack_retries_below_limit_then_moves_to_dead_at_limit() {
        let mut relay = relay_with(2, &["a"]);
        assert_eq!(leased_ids(&relay.lease_batch(1, 0, 100)), vec!["a"]);
        assert_eq!(relay.nack(&"a".to_owned()), NackOutcome::RetryPending);
        assert_eq!(leased_ids(&relay.lease_batch(1, 1, 100)), vec!["a"]);
        assert_eq!(relay.attempts(&"a".to_owned()), Some(2));
        assert_eq!(relay.nack(&"a".to_owned()), NackOutcome::MovedToDead);
        assert_eq!(relay.pending_count(), 0);
        assert_eq!(relay.dead_count(), 1);
        assert_eq!(
            relay.take_dead(),
            vec![("a".to_owned(), "payload-a".to_owned())]
        );
        assert_eq!(relay.dead_count(), 0);
        assert_eq!(relay.take_dead().len(), 0);
    }

    #[test]
    fn nack_unknown_id_changes_nothing() {
        let mut relay = relay_with(1, &["a"]);
        assert_eq!(relay.nack(&"missing".to_owned()), NackOutcome::Unknown);
        assert_eq!(relay.pending_count(), 1);
        assert_eq!(relay.dead_count(), 0);
        assert_eq!(relay.attempts(&"a".to_owned()), Some(0));
    }
}
