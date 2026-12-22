//! Append framed records to a journal segment and track when it should rotate.

use crate::record_frame::record_frame;
pub use crate::segment_rotation::SegmentRotationPolicy;
use std::io::{self, Write};
use std::num::NonZeroU32;

/// Bytes one frame adds around its payload: magic, length and checksum fields
/// written by `record_frame` (4 bytes each).
pub const FRAME_HEADER_BYTES: usize = 12;

/// Writes checksummed record frames to one segment writer and counts segment usage.
///
/// `append` frames each payload with `record_frame` and writes the whole frame, so
/// a failed append never advances the segment counters even though the underlying
/// writer may hold a partial frame. `should_rotate` estimates the next record as
/// payload length plus [`FRAME_HEADER_BYTES`] and delegates to the policy.
///
/// Rotation is two explicit steps, because this writer cannot know where a
/// replacement writer should go on a flush failure: call
/// [`JournalWriter::flush`] and handle its error, then call
/// [`JournalWriter::rotate`], which only swaps the writer, resets the segment
/// counters and re-bases the segment age. Rotating without flushing first may lose
/// buffered bytes in the returned old writer.
///
/// ```
/// use app_components::journal_writer::{JournalWriter, SegmentRotationPolicy};
/// use std::num::NonZeroU32;
/// let policy = SegmentRotationPolicy::new(64, 0)?;
/// let limit = NonZeroU32::new(16).ok_or("positive limit")?;
/// let mut journal = JournalWriter::new(Vec::new(), policy, 0, limit);
/// assert_eq!(journal.append(b"abc")?, 15);
/// assert_eq!(journal.segment_bytes(), 15);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug)]
pub struct JournalWriter<W> {
    writer: W,
    policy: SegmentRotationPolicy,
    opened_at_tick: u64,
    max_payload: NonZeroU32,
    segment_bytes: u64,
    segment_records: u64,
}

impl<W: Write> JournalWriter<W> {
    /// Creates a writer for a fresh segment opened at `opened_at_tick`.
    #[must_use]
    pub const fn new(
        writer: W,
        policy: SegmentRotationPolicy,
        opened_at_tick: u64,
        max_payload: NonZeroU32,
    ) -> Self {
        Self {
            writer,
            policy,
            opened_at_tick,
            max_payload,
            segment_bytes: 0,
            segment_records: 0,
        }
    }

    /// Frames and writes one payload, returning the frame length in bytes.
    ///
    /// # Errors
    ///
    /// Returns the framing error for a payload above the configured limit, or the
    /// writer's I/O error; neither advances [`JournalWriter::segment_bytes`].
    pub fn append(&mut self, payload: &[u8]) -> io::Result<u64> {
        let frame = record_frame(payload, self.max_payload)?;
        self.writer.write_all(&frame)?;
        let written = u64::try_from(frame.len()).unwrap_or(u64::MAX);
        self.segment_bytes = self.segment_bytes.saturating_add(written);
        self.segment_records = self.segment_records.saturating_add(1);
        Ok(written)
    }

    /// Returns framed bytes written to the current segment.
    #[must_use]
    pub const fn segment_bytes(&self) -> u64 {
        self.segment_bytes
    }

    /// Returns records appended to the current segment.
    #[must_use]
    pub const fn segment_records(&self) -> u64 {
        self.segment_records
    }

    /// Returns the tick at which the current segment was opened.
    #[must_use]
    pub const fn opened_at_tick(&self) -> u64 {
        self.opened_at_tick
    }

    /// Returns the rotation policy in effect.
    #[must_use]
    pub const fn policy(&self) -> SegmentRotationPolicy {
        self.policy
    }

    /// Returns whether the policy rotates before a payload of `next_payload_len`
    /// bytes at `now_tick`, counting its framed length.
    #[must_use]
    pub fn should_rotate(&self, next_payload_len: usize, now_tick: u64) -> bool {
        let framed_len = next_payload_len.saturating_add(FRAME_HEADER_BYTES);
        self.policy.should_rotate(
            self.segment_bytes,
            u64::try_from(framed_len).unwrap_or(u64::MAX),
            self.opened_at_tick,
            now_tick,
        )
    }

    /// Flushes the current segment writer; call this before rotating.
    ///
    /// # Errors
    ///
    /// Returns the writer's I/O error.
    pub fn flush(&mut self) -> io::Result<()> {
        self.writer.flush()
    }

    /// Swaps in `next` as a fresh segment opened at `now_tick`, returning the old
    /// writer and resetting the segment counters.
    ///
    /// This does not flush; flush first and handle that error before rotating.
    pub fn rotate(&mut self, next: W, now_tick: u64) -> W {
        let old = std::mem::replace(&mut self.writer, next);
        self.segment_bytes = 0;
        self.segment_records = 0;
        self.opened_at_tick = now_tick;
        old
    }

    /// Borrows the current segment writer.
    #[must_use]
    pub const fn get_ref(&self) -> &W {
        &self.writer
    }

    /// Consumes this journal and returns the current segment writer.
    #[must_use]
    pub fn into_inner(self) -> W {
        self.writer
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn append_writes_the_frame_and_counts_its_length() {
        let mut writer = journal(1_000, 0);
        assert_eq!(writer.append(b"abc").expect("append record"), 15);
        assert_eq!(writer.segment_bytes(), 15);
        assert_eq!(writer.segment_records(), 1);
        assert_eq!(
            writer.into_inner(),
            [
                b'F', b'L', b'0', b'1', 3, 0, 0, 0, 194, 65, 36, 53, b'a', b'b', b'c'
            ]
        );
    }

    #[test]
    fn append_accumulates_segment_bytes_and_records() {
        let mut writer = journal(1_000, 0);
        assert_eq!(writer.append(b"").expect("append empty record"), 12);
        assert_eq!(writer.append(b"ab").expect("append record"), 14);
        assert_eq!(writer.segment_bytes(), 26);
        assert_eq!(writer.segment_records(), 2);
        assert_eq!(writer.get_ref().len(), 26);
    }

    #[test]
    fn oversized_payload_is_rejected_without_counting() {
        let mut writer = journal(1_000, 0);
        let error = writer
            .append(b"12345678901234567")
            .expect_err("payload above the limit");
        assert_eq!(error.kind(), io::ErrorKind::InvalidInput);
        assert_eq!(writer.segment_bytes(), 0);
        assert_eq!(writer.segment_records(), 0);
        assert_eq!(writer.into_inner(), [] as [u8; 0]);
    }

    #[test]
    fn should_rotate_counts_framing_in_the_next_record() {
        let mut writer = journal(30, 0);
        assert!(!writer.should_rotate(100, 10));
        writer.append(b"ab").expect("append record");
        assert!(!writer.should_rotate(4, 10));
        assert!(writer.should_rotate(5, 10));
    }

    #[test]
    fn should_rotate_uses_segment_age_when_enabled() {
        let mut writer = journal(1_000, 5);
        writer.append(b"ab").expect("append record");
        assert!(!writer.should_rotate(1, 14));
        assert!(writer.should_rotate(1, 15));
    }

    #[test]
    fn rotate_returns_the_old_writer_and_resets_the_segment() {
        let mut writer = journal(30, 0);
        writer.append(b"abc").expect("append record");
        writer.flush().expect("flush before rotate");
        let old = writer.rotate(Vec::new(), 40);
        assert_eq!(old.len(), 15);
        assert_eq!(writer.segment_bytes(), 0);
        assert_eq!(writer.segment_records(), 0);
        assert_eq!(writer.opened_at_tick(), 40);
        assert!(!writer.should_rotate(100, 40));
        assert_eq!(writer.append(b"x").expect("append to new segment"), 13);
        assert_eq!(writer.into_inner().len(), 13);
    }

    #[test]
    fn policy_and_open_time_are_reported() {
        let writer = journal(30, 7);
        assert_eq!(writer.policy().max_segment_bytes(), 30);
        assert_eq!(writer.policy().max_segment_age_ticks(), 7);
        assert_eq!(writer.opened_at_tick(), 10);
    }

    fn journal(max_segment_bytes: u64, max_segment_age_ticks: u64) -> JournalWriter<Vec<u8>> {
        let policy = SegmentRotationPolicy::new(max_segment_bytes, max_segment_age_ticks)
            .expect("valid policy");
        let limit = NonZeroU32::new(16).expect("positive payload limit");
        JournalWriter::new(Vec::new(), policy, 10, limit)
    }
}
