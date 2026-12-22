//! Track unacknowledged payloads until they are acked or due to resend.

use std::hash::Hash;

/// One tracked payload and its delivery bookkeeping.
struct Entry<K, T> {
    key: K,
    payload: T,
    attempts: usize,
    last_sent_tick: u64,
}

/// Unacknowledged payloads awaiting an ack or a retransmission.
///
/// Entries live in a `Vec` in insertion order, which suits the small
/// in-flight windows this queue is meant for; lookups scan linearly.
pub struct RetransmissionQueue<K, T> {
    entries: Vec<Entry<K, T>>,
}

impl<K: Eq + Hash + Clone, T> RetransmissionQueue<K, T> {
    /// Create an empty retransmission queue.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            entries: Vec::new(),
        }
    }

    /// Start tracking `payload` under `key` as sent at `now_tick`.
    ///
    /// The first send counts as attempt 1.
    ///
    /// # Errors
    /// Returns `(key, payload)` unchanged when the key is already
    /// tracked, so the caller can reuse or drop them.
    pub fn track(&mut self, key: K, payload: T, now_tick: u64) -> Result<(), (K, T)> {
        if self.entries.iter().any(|entry| entry.key == key) {
            return Err((key, payload));
        }
        self.entries.push(Entry {
            key,
            payload,
            attempts: 1,
            last_sent_tick: now_tick,
        });
        Ok(())
    }

    /// Return keys whose last send is at least `timeout_ticks` old.
    ///
    /// Keys come back in insertion order. A `now_tick` behind a send
    /// tick counts as zero elapsed for that entry.
    #[must_use]
    pub fn due(&self, now_tick: u64, timeout_ticks: u64) -> Vec<K> {
        self.entries
            .iter()
            .filter(|entry| now_tick.saturating_sub(entry.last_sent_tick) >= timeout_ticks)
            .map(|entry| entry.key.clone())
            .collect()
    }

    /// Record a resend of `key` at `now_tick`.
    ///
    /// Increments the attempt count and returns the new count, or
    /// `None` when the key is not tracked.
    pub fn mark_sent(&mut self, key: &K, now_tick: u64) -> Option<usize> {
        let entry = self.entries.iter_mut().find(|entry| &entry.key == key)?;
        entry.attempts = entry.attempts.saturating_add(1);
        entry.last_sent_tick = now_tick;
        Some(entry.attempts)
    }

    /// Stop tracking `key`, returning its payload when present.
    pub fn ack(&mut self, key: &K) -> Option<T> {
        let position = self.entries.iter().position(|entry| &entry.key == key)?;
        Some(self.entries.remove(position).payload)
    }

    /// Return how many times `key` has been sent, if tracked.
    #[must_use]
    pub fn attempts(&self, key: &K) -> Option<usize> {
        self.entries
            .iter()
            .find(|entry| &entry.key == key)
            .map(|entry| entry.attempts)
    }

    /// Borrow the payload tracked under `key`, if any.
    #[must_use]
    pub fn payload(&self, key: &K) -> Option<&T> {
        self.entries
            .iter()
            .find(|entry| &entry.key == key)
            .map(|entry| &entry.payload)
    }

    /// Return how many payloads are tracked.
    #[must_use]
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// Return whether nothing is tracked.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

impl<K: Eq + Hash + Clone, T> Default for RetransmissionQueue<K, T> {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_queue_is_empty_and_nothing_is_due() {
        let queue = RetransmissionQueue::<u8, u8>::new();
        assert!(queue.is_empty());
        assert_eq!(queue.len(), 0);
        assert_eq!(queue.due(1_000, 0), Vec::<u8>::new());
        assert_eq!(queue.attempts(&1), None);
        assert_eq!(queue.payload(&1), None);
    }

    #[test]
    fn track_starts_at_one_attempt_with_payload_borrowable() {
        let mut queue = RetransmissionQueue::new();
        queue.track("a", vec![1_u8, 2], 10).expect("first track");
        assert_eq!(queue.len(), 1);
        assert_eq!(queue.attempts(&"a"), Some(1));
        assert_eq!(queue.payload(&"a"), Some(&vec![1, 2]));
    }

    #[test]
    fn duplicate_track_returns_key_and_payload_unchanged() {
        let mut queue = RetransmissionQueue::new();
        queue
            .track(7_u8, String::from("first"), 0)
            .expect("first track");
        let rejected = queue
            .track(7, String::from("second"), 5)
            .expect_err("duplicate key is rejected");
        assert_eq!(rejected, (7, String::from("second")));
        assert_eq!(queue.payload(&7).map(String::as_str), Some("first"));
        assert_eq!(queue.attempts(&7), Some(1));
        assert_eq!(queue.len(), 1);
    }

    #[test]
    fn due_lists_timed_out_keys_in_insertion_order() {
        let mut queue = RetransmissionQueue::new();
        queue.track("old", 1_u8, 0).expect("track old");
        queue.track("newer", 2_u8, 8).expect("track newer");
        queue.track("oldest", 3_u8, 0).expect("track oldest");
        // At tick 10 with timeout 5, sends at 0 are due, the one at 8 is not.
        assert_eq!(queue.due(10, 5), ["old", "oldest"]);
        // Elapsed exactly equal to the timeout counts as due.
        assert_eq!(queue.due(13, 5), ["old", "newer", "oldest"]);
        assert_eq!(queue.due(4, 5), Vec::<&str>::new());
    }

    #[test]
    fn due_with_clock_behind_a_send_counts_zero_elapsed() {
        let mut queue = RetransmissionQueue::new();
        queue.track("a", 1_u8, 100).expect("track");
        assert_eq!(queue.due(50, 1), Vec::<&str>::new());
        assert_eq!(queue.due(50, 0), ["a"]);
    }

    #[test]
    fn mark_sent_increments_attempts_and_delays_due() {
        let mut queue = RetransmissionQueue::new();
        queue.track("a", 1_u8, 0).expect("track");
        assert_eq!(queue.due(10, 5), ["a"]);
        assert_eq!(queue.mark_sent(&"a", 10), Some(2));
        assert_eq!(queue.attempts(&"a"), Some(2));
        assert_eq!(queue.due(10, 5), Vec::<&str>::new());
        assert_eq!(queue.due(15, 5), ["a"]);
        assert_eq!(queue.mark_sent(&"ghost", 10), None);
    }

    #[test]
    fn ack_removes_and_returns_the_payload() {
        let mut queue = RetransmissionQueue::new();
        queue.track("a", vec![9_u8], 0).expect("track a");
        queue.track("b", vec![8_u8], 0).expect("track b");
        assert_eq!(queue.ack(&"a"), Some(vec![9]));
        assert_eq!(queue.ack(&"a"), None);
        assert_eq!(queue.len(), 1);
        assert_eq!(queue.due(100, 5), ["b"]);
        assert_eq!(queue.ack(&"b"), Some(vec![8]));
        assert!(queue.is_empty());
    }
}
