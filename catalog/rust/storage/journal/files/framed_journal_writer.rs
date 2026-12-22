//! Batched framed journal writer: group payloads, then frame them durably.

pub use crate::commit_batcher::{BatcherConfigError, CommitBatcher};
pub use crate::journal_writer::{JournalWriter, SegmentRotationPolicy};
use std::io::{self, Write};
use std::num::NonZeroU32;

/// What one [`FramedJournalWriter::append`] did with its payload.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AppendOutcome {
    /// The payload joined the pending batch; nothing was written yet.
    Buffered,
    /// The payload completed a batch and every record in it was written.
    FlushedBatch {
        /// Number of records in the batch that was written.
        records: usize,
    },
}

/// Journal writer that groups payloads into batches before framing them.
///
/// Appends accumulate in a [`CommitBatcher`] until its count or byte
/// limit fires; only then are the payloads framed and written through a
/// [`JournalWriter`], so one underlying segment receives a burst of
/// complete frames per batch. [`FramedJournalWriter::flush`] forces the
/// pending batch out (on a timer or at shutdown) and flushes the
/// segment writer.
///
/// A batch is not atomic: if writing fails partway through a batch, the
/// records already written stay written and the rest of the batch is
/// lost with the error, because the batcher handed the whole batch
/// over. Callers that need per-record certainty must treat an `Err` as
/// an unknown prefix written and reconcile on recovery, exactly as
/// with a torn journal tail. Rotation follows the journal writer's
/// rule — this type flushes the pending batch first, then swaps the
/// segment — so no buffered record is stranded in the old segment.
#[derive(Debug)]
pub struct FramedJournalWriter<W: Write> {
    writer: JournalWriter<W>,
    batcher: CommitBatcher<Vec<u8>>,
}

impl<W: Write> FramedJournalWriter<W> {
    /// Create a writer batching up to `max_records` payloads or
    /// `max_batch_bytes` total payload bytes per batch.
    ///
    /// # Errors
    /// Returns [`BatcherConfigError`] when either batch limit is zero.
    pub fn new(
        writer: W,
        policy: SegmentRotationPolicy,
        opened_at_tick: u64,
        max_payload: NonZeroU32,
        max_records: usize,
        max_batch_bytes: usize,
    ) -> Result<Self, BatcherConfigError> {
        Ok(Self {
            writer: JournalWriter::new(writer, policy, opened_at_tick, max_payload),
            batcher: CommitBatcher::new(max_records, max_batch_bytes)?,
        })
    }

    /// Buffer `payload`, writing the batch out when a limit fires.
    ///
    /// # Errors
    /// Propagates framing and writer failures from the batch that this
    /// payload completed; an earlier prefix of that batch may already
    /// be written (see the type documentation).
    pub fn append(&mut self, payload: Vec<u8>) -> io::Result<AppendOutcome> {
        let payload_bytes = payload.len();
        match self.batcher.push(payload, payload_bytes) {
            None => Ok(AppendOutcome::Buffered),
            Some(batch) => {
                let records = batch.len();
                self.write_batch(&batch)?;
                Ok(AppendOutcome::FlushedBatch { records })
            }
        }
    }

    /// Write out any pending batch and flush the segment writer.
    ///
    /// Returns how many records were pending and written.
    ///
    /// # Errors
    /// Propagates framing, write and flush failures, with the same
    /// partial-batch caveat as [`FramedJournalWriter::append`].
    pub fn flush(&mut self) -> io::Result<usize> {
        let batch = self.batcher.flush();
        self.write_batch(&batch)?;
        self.writer.flush()?;
        Ok(batch.len())
    }

    /// Return whether the segment should rotate before a payload of
    /// `next_payload_len` bytes at `now_tick`.
    ///
    /// This counts framed bytes already written, like the underlying
    /// writer; payloads still pending in the batch are not segment
    /// bytes yet and are not counted.
    #[must_use]
    pub fn should_rotate(&self, next_payload_len: usize, now_tick: u64) -> bool {
        self.writer.should_rotate(next_payload_len, now_tick)
    }

    /// Flush the pending batch, then rotate to `next` as a fresh
    /// segment opened at `now_tick`, returning the old writer.
    ///
    /// # Errors
    /// Propagates the pre-rotation flush failure; on `Err` the segment
    /// is not swapped, so the caller can retry or abandon the old
    /// writer knowing where the records stand.
    pub fn rotate(&mut self, next: W, now_tick: u64) -> io::Result<W> {
        self.flush()?;
        Ok(self.writer.rotate(next, now_tick))
    }

    /// Return how many payloads are waiting in the pending batch.
    #[must_use]
    pub fn pending_count(&self) -> usize {
        self.batcher.pending_count()
    }

    /// Return framed bytes written to the current segment.
    #[must_use]
    pub fn segment_bytes(&self) -> u64 {
        self.writer.segment_bytes()
    }

    /// Return records written to the current segment.
    #[must_use]
    pub fn segment_records(&self) -> u64 {
        self.writer.segment_records()
    }

    /// Borrow the current segment writer.
    #[must_use]
    pub fn get_ref(&self) -> &W {
        self.writer.get_ref()
    }

    /// Consume this writer, returning the segment writer and any
    /// payloads still pending unwritten, so nothing is silently lost.
    #[must_use]
    pub fn into_inner(mut self) -> (W, Vec<Vec<u8>>) {
        let pending = self.batcher.flush();
        (self.writer.into_inner(), pending)
    }

    /// Frame and write every payload in `batch`, in order.
    fn write_batch(&mut self, batch: &[Vec<u8>]) -> io::Result<()> {
        for payload in batch {
            self.writer.append(payload)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn framed(max_records: usize, max_batch_bytes: usize) -> FramedJournalWriter<Vec<u8>> {
        let policy = SegmentRotationPolicy::new(1024, 0).expect("valid policy");
        let limit = NonZeroU32::new(16).expect("positive payload limit");
        FramedJournalWriter::new(Vec::new(), policy, 0, limit, max_records, max_batch_bytes)
            .expect("valid batcher")
    }

    #[test]
    fn zero_batch_limits_are_rejected() {
        let policy = SegmentRotationPolicy::new(1024, 0).expect("valid policy");
        let limit = NonZeroU32::new(16).expect("positive payload limit");
        assert_eq!(
            FramedJournalWriter::new(Vec::<u8>::new(), policy, 0, limit, 0, 16).err(),
            Some(BatcherConfigError::ZeroMaxRecords)
        );
        assert_eq!(
            FramedJournalWriter::new(Vec::<u8>::new(), policy, 0, limit, 4, 0).err(),
            Some(BatcherConfigError::ZeroMaxBytes)
        );
    }

    #[test]
    fn appends_buffer_until_the_record_limit_flushes_a_batch() -> io::Result<()> {
        let mut writer = framed(3, 1024);
        assert_eq!(writer.append(b"a".to_vec())?, AppendOutcome::Buffered);
        assert_eq!(writer.append(b"bb".to_vec())?, AppendOutcome::Buffered);
        assert_eq!(writer.pending_count(), 2);
        assert_eq!(writer.segment_records(), 0);
        assert_eq!(
            writer.append(b"ccc".to_vec())?,
            AppendOutcome::FlushedBatch { records: 3 }
        );
        assert_eq!(writer.pending_count(), 0);
        assert_eq!(writer.segment_records(), 3);
        // Frames are payload + 12 bytes: 13 + 14 + 15.
        assert_eq!(writer.segment_bytes(), 42);
        let (bytes, pending) = writer.into_inner();
        assert_eq!(bytes.len(), 42);
        assert_eq!(pending.len(), 0);
        Ok(())
    }

    #[test]
    fn the_byte_limit_flushes_a_batch_before_the_record_limit() -> io::Result<()> {
        let mut writer = framed(100, 5);
        assert_eq!(writer.append(b"ab".to_vec())?, AppendOutcome::Buffered);
        assert_eq!(
            writer.append(b"cde".to_vec())?,
            AppendOutcome::FlushedBatch { records: 2 }
        );
        // A single oversized record flushes alone.
        assert_eq!(
            writer.append(b"123456".to_vec())?,
            AppendOutcome::FlushedBatch { records: 1 }
        );
        Ok(())
    }

    #[test]
    fn flush_writes_the_pending_batch_and_reports_its_size() -> io::Result<()> {
        let mut writer = framed(10, 1024);
        writer.append(b"one".to_vec())?;
        assert_eq!(writer.flush()?, 1);
        assert_eq!(writer.flush()?, 0);
        assert_eq!(writer.get_ref().len(), 15);
        assert_eq!(writer.segment_records(), 1);
        Ok(())
    }

    #[test]
    fn rotate_flushes_pending_records_into_the_old_segment() -> io::Result<()> {
        let mut writer = framed(10, 1024);
        writer.append(b"ab".to_vec())?;
        let old = writer.rotate(Vec::new(), 7)?;
        assert_eq!(old.len(), 14);
        assert_eq!(writer.segment_bytes(), 0);
        assert_eq!(writer.segment_records(), 0);
        writer.append(b"z".to_vec())?;
        writer.flush()?;
        let (bytes, _) = writer.into_inner();
        assert_eq!(bytes.len(), 13);
        Ok(())
    }

    #[test]
    fn oversized_payload_in_a_batch_writes_the_prefix_then_errors() -> io::Result<()> {
        let mut writer = framed(2, 1024);
        writer.append(b"ok".to_vec())?;
        let error = writer
            .append(b"this payload is over the limit".to_vec())
            .unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::InvalidInput);
        // The first record of the batch was already written.
        assert_eq!(writer.segment_records(), 1);
        assert_eq!(writer.pending_count(), 0);
        Ok(())
    }

    #[test]
    fn into_inner_hands_back_unwritten_pending_payloads() -> io::Result<()> {
        let mut writer = framed(10, 1024);
        writer.append(b"held".to_vec())?;
        let (bytes, pending) = writer.into_inner();
        assert_eq!(bytes.len(), 0);
        assert_eq!(pending, [b"held".to_vec()]);
        Ok(())
    }
}
