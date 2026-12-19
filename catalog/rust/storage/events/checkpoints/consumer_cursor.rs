//! Transactional cursor arithmetic for contiguous event consumption.
/// A consumer's exclusive next-event offset.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ConsumerCursor {
    next: u64,
}
impl ConsumerCursor {
    /// Resumes at the supplied offset.
    #[must_use]
    pub fn new(next: u64) -> Self {
        Self { next }
    }
    /// Returns the offset of the next unapplied event.
    #[must_use]
    pub fn next(self) -> u64 {
        self.next
    }
    /// Commits the cursor advance for a batch starting at its current position.
    /// Rejects skipped/duplicate batches and overflow without changing the cursor.
    pub fn advance(&mut self, start: u64, count: u64) -> bool {
        if start != self.next {
            return false;
        }
        let Some(next) = start.checked_add(count) else {
            return false;
        };
        self.next = next;
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn advances_exactly_by_applied_event_count() {
        let mut cursor = ConsumerCursor::new(10);
        assert!(cursor.advance(10, 3));
        assert_eq!(cursor.next(), 13);
        assert!(cursor.advance(13, 2));
        assert_eq!(cursor.next(), 15);
    }
    #[test]
    fn empty_batch_at_maximum_offset_is_no_op() {
        let mut cursor = ConsumerCursor::new(u64::MAX);
        assert!(cursor.advance(u64::MAX, 0));
        assert_eq!(cursor.next(), u64::MAX);
    }
    #[test]
    fn duplicate_future_and_overflowing_batches_preserve_cursor() {
        let mut cursor = ConsumerCursor::new(10);
        assert!(!cursor.advance(9, 3));
        assert!(!cursor.advance(11, 1));
        assert!(!cursor.advance(10, u64::MAX));
        assert_eq!(cursor.next(), 10);
    }
}
