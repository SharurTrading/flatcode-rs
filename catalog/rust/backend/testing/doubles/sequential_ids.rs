//! Issue deterministic sequential ids in tests.

/// Hands out ids one step at a time from a chosen starting value.
///
/// At `u64::MAX` the sequence saturates: every further `next_id`
/// returns `u64::MAX` again instead of wrapping, so exhaustion shows
/// up as repeated maximum ids in a failing test.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SequentialIds {
    next: u64,
    issued: u64,
}

impl SequentialIds {
    /// Create a source whose first issued id is `first_id`.
    #[must_use]
    pub const fn new(first_id: u64) -> Self {
        Self {
            next: first_id,
            issued: 0,
        }
    }

    /// Issue the next id, saturating at `u64::MAX`.
    pub fn next_id(&mut self) -> u64 {
        let id = self.next;
        self.next = self.next.saturating_add(1);
        self.issued = self.issued.saturating_add(1);
        id
    }

    /// Return the id the next `next_id` call will issue.
    #[must_use]
    pub const fn peek_next(&self) -> u64 {
        self.next
    }

    /// Return how many ids have been issued since creation or reset.
    #[must_use]
    pub const fn issued(&self) -> u64 {
        self.issued
    }

    /// Restart the sequence at `first_id` and zero the issued count.
    pub fn reset(&mut self, first_id: u64) {
        self.next = first_id;
        self.issued = 0;
    }
}

impl Default for SequentialIds {
    fn default() -> Self {
        Self::new(0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_starts_at_zero() {
        let mut ids = SequentialIds::default();
        assert_eq!(ids.peek_next(), 0);
        assert_eq!(ids.next_id(), 0);
        assert_eq!(ids.next_id(), 1);
        assert_eq!(ids.issued(), 2);
    }

    #[test]
    fn issues_sequentially_from_chosen_first_id() {
        let mut ids = SequentialIds::new(41);
        assert_eq!(ids.next_id(), 41);
        assert_eq!(ids.next_id(), 42);
        assert_eq!(ids.next_id(), 43);
        assert_eq!(ids.issued(), 3);
        assert_eq!(ids.peek_next(), 44);
    }

    #[test]
    fn peek_next_does_not_issue() {
        let mut ids = SequentialIds::new(7);
        assert_eq!(ids.peek_next(), 7);
        assert_eq!(ids.peek_next(), 7);
        assert_eq!(ids.issued(), 0);
        assert_eq!(ids.next_id(), 7);
        assert_eq!(ids.peek_next(), 8);
    }

    #[test]
    fn saturates_at_max_instead_of_wrapping() {
        let mut ids = SequentialIds::new(u64::MAX.saturating_sub(1));
        assert_eq!(ids.next_id(), u64::MAX.saturating_sub(1));
        assert_eq!(ids.next_id(), u64::MAX);
        assert_eq!(ids.next_id(), u64::MAX);
        assert_eq!(ids.peek_next(), u64::MAX);
        assert_eq!(ids.issued(), 3);
    }

    #[test]
    fn reset_restarts_sequence_and_zeroes_issued() {
        let mut ids = SequentialIds::new(10);
        assert_eq!(ids.next_id(), 10);
        assert_eq!(ids.next_id(), 11);
        ids.reset(100);
        assert_eq!(ids.issued(), 0);
        assert_eq!(ids.peek_next(), 100);
        assert_eq!(ids.next_id(), 100);
        assert_eq!(ids.issued(), 1);
    }

    #[test]
    fn reset_to_same_start_replays_the_same_ids() {
        let mut ids = SequentialIds::new(5);
        let first_run = [ids.next_id(), ids.next_id(), ids.next_id()];
        ids.reset(5);
        let second_run = [ids.next_id(), ids.next_id(), ids.next_id()];
        assert_eq!(first_run, [5, 6, 7]);
        assert_eq!(second_run, first_run);
    }
}
