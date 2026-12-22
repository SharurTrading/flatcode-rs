//! Group records into batches bounded by count and bytes for group commit.

use std::fmt;

/// Batcher configuration is invalid.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BatcherConfigError {
    /// The maximum record count is zero.
    ZeroMaxRecords,
    /// The maximum byte total is zero.
    ZeroMaxBytes,
}

impl fmt::Display for BatcherConfigError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ZeroMaxRecords => formatter.write_str("max records must be positive"),
            Self::ZeroMaxBytes => formatter.write_str("max bytes must be positive"),
        }
    }
}

impl std::error::Error for BatcherConfigError {}

/// Accumulates records until a count or byte limit triggers a batch.
///
/// Group commit amortizes one durable write over many records: the
/// caller pushes each record with its encoded byte size, commits any
/// batch `push` flushes out, and calls `flush` itself when it cannot
/// wait for a limit (for example on a timer or at shutdown).
#[derive(Debug)]
pub struct CommitBatcher<T> {
    max_records: usize,
    max_bytes: usize,
    pending: Vec<T>,
    pending_bytes: usize,
}

impl<T> CommitBatcher<T> {
    /// Create a batcher bounded by record count and total bytes.
    ///
    /// # Errors
    /// Returns `ZeroMaxRecords` if `max_records` is zero and
    /// `ZeroMaxBytes` if `max_bytes` is zero.
    pub fn new(max_records: usize, max_bytes: usize) -> Result<Self, BatcherConfigError> {
        if max_records == 0 {
            return Err(BatcherConfigError::ZeroMaxRecords);
        }
        if max_bytes == 0 {
            return Err(BatcherConfigError::ZeroMaxBytes);
        }
        Ok(Self {
            max_records,
            max_bytes,
            pending: Vec::new(),
            pending_bytes: 0,
        })
    }

    /// Add `record` of `record_bytes` encoded bytes to the pending batch.
    ///
    /// Returns the flushed batch when the pending count reaches the
    /// record limit or the pending byte total reaches the byte limit,
    /// and `None` while the batch keeps accumulating. A single record
    /// larger than the byte limit therefore flushes alone.
    pub fn push(&mut self, record: T, record_bytes: usize) -> Option<Vec<T>> {
        self.pending.push(record);
        self.pending_bytes = self.pending_bytes.saturating_add(record_bytes);
        if self.pending.len() >= self.max_records || self.pending_bytes >= self.max_bytes {
            return Some(self.flush());
        }
        None
    }

    /// Take the pending batch, possibly empty, and reset the counters.
    #[must_use]
    pub fn flush(&mut self) -> Vec<T> {
        self.pending_bytes = 0;
        std::mem::take(&mut self.pending)
    }

    /// Return how many records are pending.
    #[must_use]
    pub fn pending_count(&self) -> usize {
        self.pending.len()
    }

    /// Return the pending records' total encoded bytes.
    #[must_use]
    pub const fn pending_bytes(&self) -> usize {
        self.pending_bytes
    }

    /// Return whether no records are pending.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.pending.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_zero_limits_with_distinct_variants() {
        assert!(matches!(
            CommitBatcher::<u8>::new(0, 10),
            Err(BatcherConfigError::ZeroMaxRecords)
        ));
        assert!(matches!(
            CommitBatcher::<u8>::new(10, 0),
            Err(BatcherConfigError::ZeroMaxBytes)
        ));
        assert!(matches!(
            CommitBatcher::<u8>::new(0, 0),
            Err(BatcherConfigError::ZeroMaxRecords)
        ));
    }

    #[test]
    fn flushes_when_record_count_limit_is_reached() {
        let mut batcher = CommitBatcher::new(3, 1_000).expect("valid config");
        assert_eq!(batcher.push(1_u8, 1), None);
        assert_eq!(batcher.push(2, 1), None);
        assert_eq!(batcher.pending_count(), 2);
        assert_eq!(batcher.push(3, 1), Some(vec![1, 2, 3]));
        assert!(batcher.is_empty());
        assert_eq!(batcher.pending_bytes(), 0);
    }

    #[test]
    fn flushes_when_byte_limit_is_reached_exactly() {
        let mut batcher = CommitBatcher::new(100, 10).expect("valid config");
        assert_eq!(batcher.push(1_u8, 4), None);
        assert_eq!(batcher.pending_bytes(), 4);
        assert_eq!(batcher.push(2, 6), Some(vec![1, 2]));
        assert_eq!(batcher.pending_count(), 0);
        assert_eq!(batcher.pending_bytes(), 0);
    }

    #[test]
    fn oversized_single_record_flushes_alone() {
        let mut batcher = CommitBatcher::new(10, 5).expect("valid config");
        assert_eq!(batcher.push(9_u8, 500), Some(vec![9]));
        assert!(batcher.is_empty());
        assert_eq!(batcher.push(1, 1), None);
        assert_eq!(batcher.pending_count(), 1);
    }

    #[test]
    fn flush_returns_partial_batch_and_resets_counters() {
        let mut batcher = CommitBatcher::new(10, 1_000).expect("valid config");
        assert_eq!(batcher.flush(), Vec::<u8>::new());
        assert_eq!(batcher.push(4_u8, 30), None);
        assert_eq!(batcher.push(5, 20), None);
        assert_eq!(batcher.pending_bytes(), 50);
        assert_eq!(batcher.flush(), [4, 5]);
        assert!(batcher.is_empty());
        assert_eq!(batcher.pending_bytes(), 0);
        assert_eq!(batcher.flush(), Vec::<u8>::new());
    }

    #[test]
    fn batches_continue_after_an_automatic_flush() {
        let mut batcher = CommitBatcher::new(2, 1_000).expect("valid config");
        assert_eq!(batcher.push(1_u8, 1), None);
        assert_eq!(batcher.push(2, 1), Some(vec![1, 2]));
        assert_eq!(batcher.push(3, 1), None);
        assert_eq!(batcher.push(4, 1), Some(vec![3, 4]));
        assert!(batcher.is_empty());
    }

    #[test]
    fn pending_bytes_saturate_instead_of_overflowing() {
        let mut batcher = CommitBatcher::new(10, usize::MAX).expect("valid config");
        assert_eq!(batcher.push(1_u8, usize::MAX.saturating_sub(1)), None);
        assert_eq!(batcher.pending_bytes(), usize::MAX.saturating_sub(1));
        // Saturating to MAX reaches the byte limit and flushes both.
        assert_eq!(batcher.push(2, 10), Some(vec![1, 2]));
        assert_eq!(batcher.pending_bytes(), 0);
    }

    #[test]
    fn zero_byte_records_count_toward_the_record_limit() {
        let mut batcher = CommitBatcher::new(2, 10).expect("valid config");
        assert_eq!(batcher.push(7_u8, 0), None);
        assert_eq!(batcher.pending_bytes(), 0);
        assert_eq!(batcher.push(8, 0), Some(vec![7, 8]));
    }
}
