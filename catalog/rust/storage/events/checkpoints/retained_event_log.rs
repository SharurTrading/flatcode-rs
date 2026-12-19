//! In-memory retained events with immutable absolute offsets.
use crate::event_replay_window::event_replay_window;
use std::num::NonZeroUsize;

/// A retained event stream whose prefix may be pruned by its owner.
#[derive(Debug)]
pub struct RetainedEventLog<T> {
    first: u64,
    head: u64,
    entries: Vec<T>,
}
impl<T> RetainedEventLog<T> {
    /// Starts empty at the supplied next absolute offset.
    #[must_use]
    pub fn new(first: u64) -> Self {
        Self {
            first,
            head: first,
            entries: Vec::new(),
        }
    }
    /// Appends events at the current exclusive head.
    /// # Errors
    /// Returns the batch unchanged on stale expected head or offset overflow.
    pub fn append(&mut self, expected: u64, entries: Vec<T>) -> Result<u64, Vec<T>> {
        if expected != self.head {
            return Err(entries);
        }
        let Some(head) = u64::try_from(entries.len())
            .ok()
            .and_then(|len| self.head.checked_add(len))
        else {
            return Err(entries);
        };
        self.entries.extend(entries);
        self.head = head;
        Ok(head)
    }
    /// Borrows a bounded replay page, or returns `None` when unavailable.
    #[must_use]
    pub fn page(&self, next: u64, limit: NonZeroUsize) -> Option<&[T]> {
        self.entries.get(event_replay_window(
            self.first,
            self.entries.len(),
            next,
            limit,
        )?)
    }
    /// Removes events strictly before the supplied offset, if within retained history.
    pub fn prune_before(&mut self, next: u64) -> bool {
        let Some(count) = next
            .checked_sub(self.first)
            .and_then(|count| usize::try_from(count).ok())
        else {
            return false;
        };
        if count > self.entries.len() {
            return false;
        }
        self.entries.drain(..count);
        self.first = next;
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pruning_preserves_absolute_offsets_and_append_head() {
        let mut log = RetainedEventLog::new(10);
        assert_eq!(log.append(10, vec![1, 2, 3]), Ok(13));
        assert!(log.prune_before(12));
        assert_eq!(log.page(12, NonZeroUsize::MAX), Some(&[3][..]));
        assert_eq!(log.append(13, vec![4]), Ok(14));
        assert_eq!(log.page(12, NonZeroUsize::MAX), Some(&[3, 4][..]));
    }
    #[test]
    fn pruning_all_events_keeps_head_addressable() {
        let mut log = RetainedEventLog::new(u64::MAX.saturating_sub(1));
        assert_eq!(
            log.append(u64::MAX.saturating_sub(1), vec![1]),
            Ok(u64::MAX)
        );
        assert!(log.prune_before(u64::MAX));
        assert_eq!(log.page(u64::MAX, NonZeroUsize::MIN), Some(&[][..]));
        assert_eq!(log.append(u64::MAX, vec![2]), Err(vec![2]));
    }
    #[test]
    fn failed_prune_and_stale_append_preserve_history() {
        let mut log = RetainedEventLog::new(10);
        assert_eq!(log.append(10, vec![1, 2]), Ok(12));
        assert!(!log.prune_before(9));
        assert!(!log.prune_before(13));
        assert_eq!(log.append(11, vec![3]), Err(vec![3]));
        assert_eq!(log.page(10, NonZeroUsize::MAX), Some(&[1, 2][..]));
        assert_eq!(log.page(9, NonZeroUsize::MIN), None);
    }
}
