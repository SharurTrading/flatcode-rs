//! A cursor that projects change-feed entries in order, never across a gap.

use crate::change_feed::ChangeFeed;

/// Outcome of one [`FeedProjector::poll`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PollOutcome {
    /// The batch was contiguous and this many entries were applied.
    Applied(usize),
    /// Unread entries were evicted before they could be applied. Nothing
    /// was applied and the cursor did not move; rebuild the projected
    /// state and resync before polling again.
    Lagged {
        /// Oldest sequence still retained by the feed.
        oldest_available: u64,
    },
}

/// Applies [`ChangeFeed`] entries in sequence order behind one cursor.
///
/// The cursor advances only over a contiguous batch. When the feed has
/// evicted entries the cursor had not read, `poll` applies nothing and
/// reports [`PollOutcome::Lagged`], so a projection can never silently
/// skip entries. The caller rebuilds its state from a snapshot, calls
/// [`FeedProjector::resync`] with the feed's oldest sequence, and then
/// resumes polling from the retained entries.
#[derive(Debug, Clone, Copy, Default)]
pub struct FeedProjector {
    cursor: u64,
}

impl FeedProjector {
    /// Creates a projector that has applied nothing (cursor 0, before
    /// the feed's first sequence).
    #[must_use]
    pub const fn new() -> Self {
        Self { cursor: 0 }
    }

    /// Applies up to `max_entries` unread entries in ascending order.
    ///
    /// Each entry is passed to `apply` as `(sequence, value)` and the
    /// cursor moves to the last applied sequence. On lag nothing is
    /// applied and the cursor is unchanged. A `max_entries` of zero
    /// applies nothing but still reports lag.
    pub fn poll<T>(
        &mut self,
        feed: &ChangeFeed<T>,
        max_entries: usize,
        apply: &mut impl FnMut(u64, &T),
    ) -> PollOutcome {
        let batch = feed.read_since(self.cursor, max_entries);
        if batch.lagged() {
            return PollOutcome::Lagged {
                oldest_available: feed.oldest_sequence().unwrap_or(0),
            };
        }
        let applied = batch.entries().len();
        for (sequence, value) in batch.entries() {
            apply(*sequence, value);
        }
        self.cursor = batch.next_cursor();
        PollOutcome::Applied(applied)
    }

    /// Resets the cursor to just before the feed's oldest retained entry.
    ///
    /// Call with `feed.oldest_sequence()` after rebuilding projected
    /// state, so the next poll applies every retained entry. An empty
    /// feed (`None`) or an oldest sequence of 0 or 1 resets the cursor
    /// to 0.
    pub fn resync(&mut self, feed_oldest_sequence: Option<u64>) {
        self.cursor = feed_oldest_sequence.map_or(0, |oldest| oldest.saturating_sub(1));
    }

    /// Returns the last applied sequence, or 0 before any entry.
    #[must_use]
    pub const fn cursor(self) -> u64 {
        self.cursor
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn feed_with(capacity: usize, values: &[&'static str]) -> ChangeFeed<&'static str> {
        let mut feed = ChangeFeed::new(capacity).expect("positive capacity");
        for value in values {
            feed.publish(*value);
        }
        feed
    }

    #[test]
    fn fresh_projector_starts_at_cursor_zero() {
        let projector = FeedProjector::new();
        assert_eq!(projector.cursor(), 0);
        assert_eq!(FeedProjector::default().cursor(), 0);
    }

    #[test]
    fn poll_applies_entries_in_order_and_advances_the_cursor() {
        let feed = feed_with(5, &["a", "b", "c"]);
        let mut projector = FeedProjector::new();
        let mut applied: Vec<(u64, &str)> = Vec::new();
        let outcome = projector.poll(&feed, 10, &mut |sequence, value: &&str| {
            applied.push((sequence, *value));
        });
        assert_eq!(outcome, PollOutcome::Applied(3));
        assert_eq!(applied, [(1, "a"), (2, "b"), (3, "c")]);
        assert_eq!(projector.cursor(), 3);
        let outcome = projector.poll(&feed, 10, &mut |sequence, value: &&str| {
            applied.push((sequence, *value));
        });
        assert_eq!(outcome, PollOutcome::Applied(0));
        assert_eq!(applied.len(), 3);
        assert_eq!(projector.cursor(), 3);
    }

    #[test]
    fn max_entries_pages_without_reapplying() {
        let feed = feed_with(5, &["a", "b", "c"]);
        let mut projector = FeedProjector::new();
        let mut applied: Vec<u64> = Vec::new();
        assert_eq!(
            projector.poll(&feed, 2, &mut |sequence, _value: &&str| {
                applied.push(sequence);
            }),
            PollOutcome::Applied(2)
        );
        assert_eq!(projector.cursor(), 2);
        assert_eq!(
            projector.poll(&feed, 2, &mut |sequence, _value: &&str| {
                applied.push(sequence);
            }),
            PollOutcome::Applied(1)
        );
        assert_eq!(applied, [1, 2, 3]);
        assert_eq!(projector.cursor(), 3);
    }

    #[test]
    fn lagged_poll_applies_nothing_and_keeps_the_cursor() {
        let feed = feed_with(2, &["a", "b", "c"]);
        let mut projector = FeedProjector::new();
        let mut applied: Vec<u64> = Vec::new();
        let outcome = projector.poll(&feed, 10, &mut |sequence, _value: &&str| {
            applied.push(sequence);
        });
        assert_eq!(
            outcome,
            PollOutcome::Lagged {
                oldest_available: 2
            }
        );
        assert_eq!(applied, [] as [u64; 0]);
        assert_eq!(projector.cursor(), 0);
    }

    #[test]
    fn resync_then_poll_applies_every_retained_entry() {
        let feed = feed_with(2, &["a", "b", "c"]);
        let mut projector = FeedProjector::new();
        let mut applied: Vec<(u64, &str)> = Vec::new();
        assert_eq!(
            projector.poll(&feed, 10, &mut |_sequence, _value: &&str| {}),
            PollOutcome::Lagged {
                oldest_available: 2
            }
        );
        projector.resync(feed.oldest_sequence());
        assert_eq!(projector.cursor(), 1);
        let outcome = projector.poll(&feed, 10, &mut |sequence, value: &&str| {
            applied.push((sequence, *value));
        });
        assert_eq!(outcome, PollOutcome::Applied(2));
        assert_eq!(applied, [(2, "b"), (3, "c")]);
        assert_eq!(projector.cursor(), 3);
    }

    #[test]
    fn resync_of_an_empty_or_first_entry_feed_resets_to_zero() {
        let mut projector = FeedProjector::new();
        projector.resync(Some(9));
        assert_eq!(projector.cursor(), 8);
        projector.resync(None);
        assert_eq!(projector.cursor(), 0);
        projector.resync(Some(9));
        projector.resync(Some(1));
        assert_eq!(projector.cursor(), 0);
        projector.resync(Some(9));
        projector.resync(Some(0));
        assert_eq!(projector.cursor(), 0);
    }

    #[test]
    fn empty_feed_and_zero_max_entries_apply_nothing_without_lag() {
        let empty = ChangeFeed::<&str>::new(2).expect("positive capacity");
        let mut projector = FeedProjector::new();
        let mut calls = 0_usize;
        assert_eq!(
            projector.poll(&empty, 10, &mut |_sequence, _value: &&str| {
                calls = calls.saturating_add(1);
            }),
            PollOutcome::Applied(0)
        );
        let feed = feed_with(2, &["a"]);
        assert_eq!(
            projector.poll(&feed, 0, &mut |_sequence, _value: &&str| {
                calls = calls.saturating_add(1);
            }),
            PollOutcome::Applied(0)
        );
        assert_eq!(calls, 0);
        assert_eq!(projector.cursor(), 0);
    }
}
