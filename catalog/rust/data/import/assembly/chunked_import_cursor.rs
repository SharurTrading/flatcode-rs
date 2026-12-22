//! Stateful bounded-batch import accumulator with global row numbers and exact stop coordinates.
//!
//! ```rust
//! use app_components::chunked_import_cursor::ChunkedImportCursor;
//! use std::num::NonZeroUsize;
//!
//! let mut cursor = ChunkedImportCursor::new(100, NonZeroUsize::MIN.saturating_add(1));
//! let first = cursor.push_chunk(&["10", "bad"], |raw| raw.parse::<u32>().map_err(|_| "nan"));
//! assert!(first.is_ok());
//! assert_eq!(cursor.next_row(), Some(102));
//! assert_eq!(cursor.accepted(), &[(100, 10)]);
//! assert_eq!(cursor.quarantined().len(), 1);
//! ```

use crate::import_row_numbers::import_row_numbers;
use std::num::NonZeroUsize;

/// A rejected row paired with its global logical row number across chunks.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QuarantinedRow<E> {
    /// Global logical row coordinate.
    pub row_number: u64,
    /// Rejection error returned for this row.
    pub error: E,
}

/// Summary of one accepted chunk push.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ChunkOutcome {
    /// Number of rows accepted in this chunk.
    pub accepted_in_chunk: usize,
    /// Number of rows quarantined in this chunk.
    pub quarantined_in_chunk: usize,
    /// Exact next logical row coordinate, or `None` once `u64::MAX` has been processed.
    pub next_row: Option<u64>,
}

/// Errors that reject a chunk atomically without mutating cursor state.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChunkCursorError {
    /// Chunk length exceeded the configured maximum batch size.
    ChunkTooLarge {
        /// Configured maximum rows per chunk.
        limit: usize,
        /// Supplied chunk length.
        actual: usize,
    },
    /// Numbering the chunk would exceed `u64::MAX`.
    RowNumberOverflow,
}

/// Accumulates accepted and quarantined rows across bounded, resumable import chunks.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChunkedImportCursor<V, E> {
    max_chunk_size: NonZeroUsize,
    next_row: Option<u64>,
    last_processed_row: Option<u64>,
    chunks_processed: usize,
    accepted: Vec<(u64, V)>,
    quarantined: Vec<QuarantinedRow<E>>,
}

impl<V, E> ChunkedImportCursor<V, E> {
    /// Creates a new cursor starting at `start_row` with a fixed per-chunk limit.
    #[must_use]
    pub const fn new(start_row: u64, max_chunk_size: NonZeroUsize) -> Self {
        Self {
            max_chunk_size,
            next_row: Some(start_row),
            last_processed_row: None,
            chunks_processed: 0,
            accepted: Vec::new(),
            quarantined: Vec::new(),
        }
    }

    /// Processes one bounded chunk, retaining accepted values and quarantined errors.
    ///
    /// Chunk size and row-number bounds are validated before `validate` runs, so
    /// errors leave cursor state unchanged.
    ///
    /// # Errors
    /// Returns [`ChunkCursorError`] if `chunk.len()` exceeds `max_chunk_size` or if
    /// global row numbering would overflow `u64`.
    pub fn push_chunk<T>(
        &mut self,
        chunk: &[T],
        mut validate: impl FnMut(&T) -> Result<V, E>,
    ) -> Result<ChunkOutcome, ChunkCursorError> {
        if chunk.len() > self.max_chunk_size.get() {
            return Err(ChunkCursorError::ChunkTooLarge {
                limit: self.max_chunk_size.get(),
                actual: chunk.len(),
            });
        }
        if chunk.is_empty() {
            return Ok(ChunkOutcome {
                accepted_in_chunk: 0,
                quarantined_in_chunk: 0,
                next_row: self.next_row,
            });
        }
        let start = self.next_row.ok_or(ChunkCursorError::RowNumberOverflow)?;
        let numbered =
            import_row_numbers(start, chunk).map_err(|_| ChunkCursorError::RowNumberOverflow)?;

        let mut accepted_in_chunk = 0_usize;
        let mut quarantined_in_chunk = 0_usize;
        let mut last = None;
        for (row_number, row) in numbered {
            last = Some(row_number);
            match validate(row) {
                Ok(value) => {
                    self.accepted.push((row_number, value));
                    accepted_in_chunk = accepted_in_chunk.saturating_add(1);
                }
                Err(error) => {
                    self.quarantined.push(QuarantinedRow { row_number, error });
                    quarantined_in_chunk = quarantined_in_chunk.saturating_add(1);
                }
            }
        }
        self.last_processed_row = last;
        self.next_row = last.and_then(|value| value.checked_add(1));
        self.chunks_processed = self.chunks_processed.saturating_add(1);

        Ok(ChunkOutcome {
            accepted_in_chunk,
            quarantined_in_chunk,
            next_row: self.next_row,
        })
    }

    /// Accepted rows with their global row numbers in arrival order.
    #[must_use]
    pub fn accepted(&self) -> &[(u64, V)] {
        &self.accepted
    }

    /// Quarantined rows with their global row numbers in arrival order.
    #[must_use]
    pub fn quarantined(&self) -> &[QuarantinedRow<E>] {
        &self.quarantined
    }

    /// Next global row coordinate to read when resuming, or `None` after `u64::MAX`.
    #[must_use]
    pub const fn next_row(&self) -> Option<u64> {
        self.next_row
    }

    /// Most recently processed global row coordinate, or `None` before any non-empty chunk.
    #[must_use]
    pub const fn last_processed_row(&self) -> Option<u64> {
        self.last_processed_row
    }

    /// Number of non-empty chunks processed so far.
    #[must_use]
    pub const fn chunks_processed(&self) -> usize {
        self.chunks_processed
    }

    /// Consumes the cursor, returning accumulated accepted and quarantined rows.
    #[must_use]
    pub fn into_parts(self) -> (Vec<(u64, V)>, Vec<QuarantinedRow<E>>) {
        (self.accepted, self.quarantined)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accumulates_across_resumed_chunks_with_exact_stop_coordinate() {
        let limit = NonZeroUsize::new(2).expect("positive limit");
        let mut first = ChunkedImportCursor::new(10, limit);
        assert_eq!(
            first.push_chunk(&["1", "bad"], |s| s.parse::<u32>().map_err(|_| "nan")),
            Ok(ChunkOutcome {
                accepted_in_chunk: 1,
                quarantined_in_chunk: 1,
                next_row: Some(12),
            })
        );
        let resume_at = first.next_row().expect("more coordinates available");
        assert_eq!(first.last_processed_row(), Some(11));
        assert_eq!(first.chunks_processed(), 1);

        let mut second = ChunkedImportCursor::new(resume_at, limit);
        assert_eq!(
            second.push_chunk(&["2", "3"], |s| s.parse::<u32>().map_err(|_| "nan")),
            Ok(ChunkOutcome {
                accepted_in_chunk: 2,
                quarantined_in_chunk: 0,
                next_row: Some(14),
            })
        );
        let (acc1, q1) = first.into_parts();
        let (acc2, q2) = second.into_parts();
        assert_eq!(acc1, [(10, 1)]);
        assert_eq!(
            q1,
            [QuarantinedRow {
                row_number: 11,
                error: "nan",
            }]
        );
        assert_eq!(acc2, [(12, 2), (13, 3)]);
        assert_eq!(q2, []);
    }

    #[test]
    fn rejects_oversized_chunk_and_overflow_without_mutating_state() {
        let limit = NonZeroUsize::new(2).expect("positive limit");
        let mut cursor = ChunkedImportCursor::new(u64::MAX, limit);
        let mut invoked = false;
        assert_eq!(
            cursor.push_chunk(&[1, 2, 3], |_| {
                invoked = true;
                Ok::<_, ()>(1)
            }),
            Err(ChunkCursorError::ChunkTooLarge {
                limit: 2,
                actual: 3
            })
        );
        assert_eq!(
            cursor.push_chunk(&[1, 2], |_| {
                invoked = true;
                Ok::<_, ()>(1)
            }),
            Err(ChunkCursorError::RowNumberOverflow)
        );
        assert!(!invoked);
        assert_eq!(cursor.last_processed_row(), None);
        assert_eq!(cursor.next_row(), Some(u64::MAX));
        assert_eq!(cursor.chunks_processed(), 0);

        assert_eq!(
            cursor.push_chunk(&[7], |v| Ok::<_, ()>(*v)),
            Ok(ChunkOutcome {
                accepted_in_chunk: 1,
                quarantined_in_chunk: 0,
                next_row: None,
            })
        );
        assert_eq!(cursor.last_processed_row(), Some(u64::MAX));
        assert_eq!(
            cursor.push_chunk(&[8], |v| Ok::<_, ()>(*v)),
            Err(ChunkCursorError::RowNumberOverflow)
        );
        assert_eq!(
            cursor.push_chunk(&[] as &[i32], |v| Ok::<_, ()>(*v)),
            Ok(ChunkOutcome {
                accepted_in_chunk: 0,
                quarantined_in_chunk: 0,
                next_row: None,
            })
        );
    }
}
