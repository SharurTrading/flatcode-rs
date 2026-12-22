//! Record a bounded prefix of a stream so it can be read again.

use std::io::{self, Read};

/// Reader adapter that records what it serves for one replay.
///
/// Bytes read from the wrapped reader are appended to a record buffer
/// up to the configured capacity; a read that crosses the capacity
/// records only the prefix that fits and marks the record overflowed.
/// `restart` rewinds to the start of the record when it is complete:
/// reads then serve the recorded prefix without touching the wrapped
/// reader, and continue into the wrapped reader where the record ends.
#[derive(Debug)]
pub struct ReplayReader<R> {
    inner: R,
    record: Vec<u8>,
    record_capacity_bytes: usize,
    overflowed: bool,
    replay_cursor: usize,
}

impl<R> ReplayReader<R> {
    /// Wrap `inner`, recording at most `record_capacity_bytes`.
    ///
    /// A capacity of zero records nothing: reads pass through, the
    /// first byte read marks the record overflowed, and `restart`
    /// always returns `false` after that.
    #[must_use]
    pub fn new(inner: R, record_capacity_bytes: usize) -> Self {
        Self {
            inner,
            record: Vec::new(),
            record_capacity_bytes,
            overflowed: false,
            replay_cursor: 0,
        }
    }

    /// Rewind to the start of the recorded prefix.
    ///
    /// Returns `false`, leaving the position unchanged, when the
    /// record overflowed and is therefore incomplete.
    pub fn restart(&mut self) -> bool {
        if self.overflowed {
            return false;
        }
        self.replay_cursor = 0;
        true
    }

    /// Return how many bytes are held in the record buffer.
    #[must_use]
    pub fn recorded_len(&self) -> usize {
        self.record.len()
    }

    /// Return whether the record is complete enough to replay.
    #[must_use]
    pub const fn can_replay(&self) -> bool {
        !self.overflowed
    }

    /// Borrow the wrapped reader.
    #[must_use]
    pub const fn get_ref(&self) -> &R {
        &self.inner
    }

    /// Consume this adapter, returning the recorded bytes and the reader.
    #[must_use]
    pub fn into_parts(self) -> (Vec<u8>, R) {
        (self.record, self.inner)
    }
}

impl<R: Read> Read for ReplayReader<R> {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        if buf.is_empty() {
            return Ok(0);
        }
        if self.replay_cursor < self.record.len() {
            let recorded = &self.record[self.replay_cursor..];
            let count = recorded.len().min(buf.len());
            buf[..count].copy_from_slice(&recorded[..count]);
            self.replay_cursor = self.replay_cursor.saturating_add(count);
            return Ok(count);
        }
        let count = self.inner.read(buf)?;
        if count > buf.len() {
            return Err(io::ErrorKind::InvalidData.into());
        }
        if count > 0 {
            let room = self.record_capacity_bytes.saturating_sub(self.record.len());
            let fits = count.min(room);
            self.record.extend_from_slice(&buf[..fits]);
            if fits < count {
                self.overflowed = true;
            }
            self.replay_cursor = self.replay_cursor.saturating_add(count);
        }
        Ok(count)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn read_restart_reads_the_same_bytes_again() {
        let mut reader = ReplayReader::new(Cursor::new(b"abcdef".to_vec()), 16);
        let mut first = Vec::new();
        reader.read_to_end(&mut first).expect("first pass");
        assert_eq!(first, b"abcdef");
        assert_eq!(reader.recorded_len(), 6);
        assert!(reader.can_replay());

        assert!(reader.restart());
        let mut second = Vec::new();
        reader.read_to_end(&mut second).expect("replay");
        assert_eq!(second, b"abcdef");
        assert_eq!(reader.recorded_len(), 6);
    }

    #[test]
    fn partial_reads_with_small_buffers_record_everything() {
        let mut reader = ReplayReader::new(&b"abcde"[..], 8);
        let mut out = Vec::new();
        let mut buffer = [0_u8; 2];
        loop {
            let count = reader.read(&mut buffer).expect("small read");
            if count == 0 {
                break;
            }
            out.extend_from_slice(&buffer[..count]);
        }
        assert_eq!(out, b"abcde");
        assert!(reader.restart());
        let mut replay = Vec::new();
        reader.read_to_end(&mut replay).expect("replay");
        assert_eq!(replay, b"abcde");
    }

    #[test]
    fn replay_continues_into_inner_past_the_recorded_prefix() {
        let mut reader = ReplayReader::new(Cursor::new(b"abcdef".to_vec()), 16);
        let mut prefix = [0_u8; 3];
        reader.read_exact(&mut prefix).expect("read prefix");
        assert_eq!(prefix, *b"abc");
        assert_eq!(reader.get_ref().position(), 3);

        assert!(reader.restart());
        let mut replayed_prefix = [0_u8; 2];
        reader
            .read_exact(&mut replayed_prefix)
            .expect("replay prefix");
        assert_eq!(replayed_prefix, *b"ab");
        // Serving the recorded prefix must not touch the inner reader.
        assert_eq!(reader.get_ref().position(), 3);

        let mut rest = Vec::new();
        reader.read_to_end(&mut rest).expect("read past record");
        assert_eq!(rest, b"cdef");
        assert_eq!(reader.recorded_len(), 6);
    }

    #[test]
    fn overflow_records_only_the_fitting_prefix_and_blocks_restart() {
        let mut reader = ReplayReader::new(Cursor::new(b"abcdef".to_vec()), 3);
        let mut out = Vec::new();
        reader.read_to_end(&mut out).expect("pass through");
        assert_eq!(out, b"abcdef");
        assert_eq!(reader.recorded_len(), 3);
        assert!(!reader.can_replay());
        assert!(!reader.restart());
        let (record, _inner) = reader.into_parts();
        assert_eq!(record, b"abc");
    }

    #[test]
    fn read_crossing_capacity_in_one_call_records_the_fitting_prefix() {
        let mut reader = ReplayReader::new(&b"abcdef"[..], 4);
        let mut buffer = [0_u8; 6];
        assert_eq!(reader.read(&mut buffer).expect("one read"), 6);
        assert_eq!(buffer, *b"abcdef");
        assert_eq!(reader.recorded_len(), 4);
        assert!(!reader.can_replay());
    }

    #[test]
    fn zero_capacity_passes_through_and_cannot_replay() {
        let mut reader = ReplayReader::new(&b"xy"[..], 0);
        assert!(reader.can_replay());
        let mut out = Vec::new();
        reader.read_to_end(&mut out).expect("pass through");
        assert_eq!(out, b"xy");
        assert_eq!(reader.recorded_len(), 0);
        assert!(!reader.can_replay());
        assert!(!reader.restart());
    }

    #[test]
    fn restart_before_any_read_is_allowed_and_reads_normally() {
        let mut reader = ReplayReader::new(&b"data"[..], 4);
        assert!(reader.restart());
        assert_eq!(reader.recorded_len(), 0);
        let mut out = Vec::new();
        reader.read_to_end(&mut out).expect("read after restart");
        assert_eq!(out, b"data");
        let (record, inner) = reader.into_parts();
        assert_eq!(record, b"data");
        assert_eq!(inner, &b""[..]);
    }

    #[test]
    fn empty_source_replays_as_empty() {
        let mut reader = ReplayReader::new(&[][..], 4);
        let mut out = Vec::new();
        reader.read_to_end(&mut out).expect("empty read");
        assert_eq!(out, Vec::<u8>::new());
        assert!(reader.restart());
        reader.read_to_end(&mut out).expect("empty replay");
        assert_eq!(out, Vec::<u8>::new());
    }
}
