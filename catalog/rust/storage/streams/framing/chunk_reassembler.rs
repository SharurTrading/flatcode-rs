//! Reassemble indexed chunks received in any order into one payload.

use std::fmt;

/// Reassembler configuration is invalid.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReassemblerConfigError {
    /// The total chunk count is zero.
    ZeroChunks,
    /// The total byte limit is zero.
    ZeroByteLimit,
    /// The requested number of chunk slots cannot be allocated.
    SlotCapacityUnavailable {
        /// Requested number of chunk slots.
        total_chunks: usize,
    },
}

impl fmt::Display for ReassemblerConfigError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ZeroChunks => formatter.write_str("total chunk count must be positive"),
            Self::ZeroByteLimit => formatter.write_str("total byte limit must be positive"),
            Self::SlotCapacityUnavailable { total_chunks } => {
                write!(formatter, "cannot allocate {total_chunks} chunk slots")
            }
        }
    }
}

impl std::error::Error for ReassemblerConfigError {}

/// Outcome of storing a chunk.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InsertOutcome {
    /// The chunk filled a previously missing slot.
    Stored,
    /// The same bytes were already stored at that index.
    DuplicateIgnored,
}

/// A chunk was rejected; the chunk is returned to the caller.
#[derive(Debug, PartialEq, Eq)]
pub enum InsertError {
    /// The index is at or beyond the configured chunk count.
    IndexOutOfRange {
        /// The rejected chunk.
        chunk: Vec<u8>,
    },
    /// Different bytes are already stored at that index.
    ConflictingChunk {
        /// The rejected chunk.
        chunk: Vec<u8>,
    },
    /// Storing the chunk would exceed the total byte limit.
    SizeLimitExceeded {
        /// The rejected chunk.
        chunk: Vec<u8>,
    },
}

impl InsertError {
    /// Recover the rejected chunk.
    #[must_use]
    pub fn into_chunk(self) -> Vec<u8> {
        match self {
            Self::IndexOutOfRange { chunk }
            | Self::ConflictingChunk { chunk }
            | Self::SizeLimitExceeded { chunk } => chunk,
        }
    }
}

impl fmt::Display for InsertError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::IndexOutOfRange { .. } => formatter.write_str("chunk index out of range"),
            Self::ConflictingChunk { .. } => {
                formatter.write_str("different chunk already stored at index")
            }
            Self::SizeLimitExceeded { .. } => {
                formatter.write_str("chunk would exceed total byte limit")
            }
        }
    }
}

impl std::error::Error for InsertError {}

/// Collects a fixed number of indexed chunks under a total byte limit.
///
/// An empty chunk is a valid stored chunk, distinct from a missing slot.
#[derive(Debug)]
pub struct ChunkReassembler {
    slots: Vec<Option<Vec<u8>>>,
    max_total_bytes: usize,
    stored_bytes: usize,
    received_count: usize,
}

impl ChunkReassembler {
    /// Create a reassembler for `total_chunks` chunks.
    ///
    /// # Errors
    /// Returns an error if `total_chunks` or `max_total_bytes` is zero,
    /// or if storage for the requested chunk slots cannot be allocated.
    pub fn new(
        total_chunks: usize,
        max_total_bytes: usize,
    ) -> Result<Self, ReassemblerConfigError> {
        if total_chunks == 0 {
            return Err(ReassemblerConfigError::ZeroChunks);
        }
        if max_total_bytes == 0 {
            return Err(ReassemblerConfigError::ZeroByteLimit);
        }
        let mut slots = Vec::new();
        slots
            .try_reserve_exact(total_chunks)
            .map_err(|_| ReassemblerConfigError::SlotCapacityUnavailable { total_chunks })?;
        slots.resize_with(total_chunks, || None);
        Ok(Self {
            slots,
            max_total_bytes,
            stored_bytes: 0,
            received_count: 0,
        })
    }

    /// Store `chunk` at `index`.
    ///
    /// # Errors
    /// Returns the chunk inside the error when the index is out of range,
    /// different bytes already occupy the index, or storing it would
    /// exceed the total byte limit counting unique stored bytes.
    pub fn insert(&mut self, index: usize, chunk: Vec<u8>) -> Result<InsertOutcome, InsertError> {
        let Some(slot) = self.slots.get_mut(index) else {
            return Err(InsertError::IndexOutOfRange { chunk });
        };
        if let Some(existing) = slot.as_ref() {
            return if *existing == chunk {
                Ok(InsertOutcome::DuplicateIgnored)
            } else {
                Err(InsertError::ConflictingChunk { chunk })
            };
        }
        let Some(new_total) = self.stored_bytes.checked_add(chunk.len()) else {
            return Err(InsertError::SizeLimitExceeded { chunk });
        };
        if new_total > self.max_total_bytes {
            return Err(InsertError::SizeLimitExceeded { chunk });
        }
        self.stored_bytes = new_total;
        self.received_count = self.received_count.saturating_add(1);
        *slot = Some(chunk);
        Ok(InsertOutcome::Stored)
    }

    /// Return indexes with no stored chunk, in ascending order.
    #[must_use]
    pub fn missing_indexes(&self) -> Vec<usize> {
        self.slots
            .iter()
            .enumerate()
            .filter_map(|(index, slot)| slot.is_none().then_some(index))
            .collect()
    }

    /// Return the number of unique chunks stored.
    #[must_use]
    pub const fn received_count(&self) -> usize {
        self.received_count
    }

    /// Return whether every index holds a chunk.
    #[must_use]
    pub fn is_complete(&self) -> bool {
        self.received_count == self.slots.len()
    }

    /// Concatenate all chunks in index order when complete.
    #[must_use]
    pub fn assemble(self) -> Option<Vec<u8>> {
        if !self.is_complete() {
            return None;
        }
        let mut output = Vec::with_capacity(self.stored_bytes);
        for chunk in self.slots.into_iter().flatten() {
            output.extend_from_slice(&chunk);
        }
        Some(output)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_zero_chunks_and_zero_byte_limit() {
        assert!(matches!(
            ChunkReassembler::new(0, 10),
            Err(ReassemblerConfigError::ZeroChunks)
        ));
        assert!(matches!(
            ChunkReassembler::new(2, 0),
            Err(ReassemblerConfigError::ZeroByteLimit)
        ));
    }

    #[test]
    fn impossible_chunk_count_returns_a_configuration_error() {
        assert!(matches!(
            ChunkReassembler::new(usize::MAX, 10),
            Err(ReassemblerConfigError::SlotCapacityUnavailable {
                total_chunks: usize::MAX,
            })
        ));
    }

    #[test]
    fn assembles_out_of_order_chunks_in_index_order() {
        let mut reassembler = ChunkReassembler::new(3, 6).expect("valid config");
        assert_eq!(
            reassembler.insert(2, b"ef".to_vec()).expect("chunk 2"),
            InsertOutcome::Stored
        );
        assert_eq!(
            reassembler.insert(0, b"ab".to_vec()).expect("chunk 0"),
            InsertOutcome::Stored
        );
        assert_eq!(reassembler.missing_indexes(), [1]);
        assert!(!reassembler.is_complete());
        reassembler.insert(1, b"cd".to_vec()).expect("chunk 1");
        assert!(reassembler.is_complete());
        assert_eq!(reassembler.received_count(), 3);
        assert_eq!(reassembler.assemble(), Some(b"abcdef".to_vec()));
    }

    #[test]
    fn incomplete_assemble_returns_none() {
        let mut reassembler = ChunkReassembler::new(2, 10).expect("valid config");
        reassembler.insert(0, b"a".to_vec()).expect("chunk 0");
        assert_eq!(reassembler.assemble(), None);
    }

    #[test]
    fn duplicate_same_bytes_is_ignored_and_not_double_counted() {
        let mut reassembler = ChunkReassembler::new(2, 3).expect("valid config");
        reassembler.insert(0, b"ab".to_vec()).expect("chunk 0");
        assert_eq!(
            reassembler.insert(0, b"ab".to_vec()).expect("duplicate"),
            InsertOutcome::DuplicateIgnored
        );
        assert_eq!(reassembler.received_count(), 1);
        reassembler.insert(1, b"c".to_vec()).expect("fits limit");
        assert_eq!(reassembler.assemble(), Some(b"abc".to_vec()));
    }

    #[test]
    fn conflicting_bytes_return_the_rejected_chunk() {
        let mut reassembler = ChunkReassembler::new(1, 10).expect("valid config");
        reassembler.insert(0, b"ab".to_vec()).expect("chunk 0");
        let error = reassembler.insert(0, b"xy".to_vec()).expect_err("conflict");
        assert_eq!(error.into_chunk(), b"xy");
        assert_eq!(reassembler.assemble(), Some(b"ab".to_vec()));
    }

    #[test]
    fn out_of_range_and_oversize_return_the_chunk() {
        let mut reassembler = ChunkReassembler::new(2, 3).expect("valid config");
        let error = reassembler
            .insert(2, b"z".to_vec())
            .expect_err("out of range");
        assert!(matches!(error, InsertError::IndexOutOfRange { .. }));
        assert_eq!(error.into_chunk(), b"z");
        reassembler.insert(0, b"ab".to_vec()).expect("chunk 0");
        let error = reassembler
            .insert(1, b"cd".to_vec())
            .expect_err("over limit");
        assert!(matches!(error, InsertError::SizeLimitExceeded { .. }));
        assert_eq!(error.into_chunk(), b"cd");
        assert_eq!(reassembler.missing_indexes(), [1]);
    }

    #[test]
    fn empty_chunk_is_stored_and_completes_payload() {
        let mut reassembler = ChunkReassembler::new(3, 2).expect("valid config");
        reassembler.insert(0, b"a".to_vec()).expect("chunk 0");
        reassembler.insert(1, Vec::new()).expect("empty chunk");
        assert_eq!(reassembler.received_count(), 2);
        assert_eq!(reassembler.missing_indexes(), [2]);
        reassembler.insert(2, b"b".to_vec()).expect("chunk 2");
        assert_eq!(reassembler.assemble(), Some(b"ab".to_vec()));
    }
}
