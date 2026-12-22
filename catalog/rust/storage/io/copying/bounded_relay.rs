//! Copy a bounded byte stream while retaining unwritten bytes across partial write failures.

use crate::pending_write::PendingWrite;
use crate::write_all_counted::WriteFailure;
use std::{
    fmt,
    io::{self, Read, Write},
    num::NonZeroUsize,
};

/// Reason a bounded stream relay stopped before clean end-of-input.
#[derive(Debug)]
pub enum RelayError {
    /// Reader returned a non-interrupted I/O error.
    Read(io::Error),
    /// Writer failed after acknowledging any prefix recorded in `WriteFailure`.
    /// Read-but-unwritten bytes remain buffered in the relay for retry.
    Write(WriteFailure),
    /// Input exceeded `limit`; `extra` is the first excess byte observed.
    LimitExceeded {
        /// Configured maximum number of copied bytes.
        limit: usize,
        /// Probed byte immediately past `limit`.
        extra: u8,
    },
    /// Chunk buffer allocation failed before reading.
    Capacity,
    /// Reader returned a byte count larger than the supplied buffer.
    InvalidReadCount,
}

impl fmt::Display for RelayError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Read(cause) => write!(formatter, "relay read failed: {cause}"),
            Self::Write(failure) => write!(formatter, "relay write failed: {failure}"),
            Self::LimitExceeded { limit, .. } => {
                write!(formatter, "relay input exceeded {limit} byte limit")
            }
            Self::Capacity => formatter.write_str("relay buffer allocation failed"),
            Self::InvalidReadCount => {
                formatter.write_str("relay reader reported an invalid byte count")
            }
        }
    }
}

impl std::error::Error for RelayError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Read(cause) => Some(cause),
            Self::Write(failure) => Some(failure),
            Self::LimitExceeded { .. } | Self::Capacity | Self::InvalidReadCount => None,
        }
    }
}

/// Bounded copier that preserves read-but-unwritten bytes in a [`PendingWrite`].
///
/// Unlike `std::io::copy(&mut reader.take(limit), &mut writer)`, this distinguishes
/// clean EOF at `limit` from truncated excess input and never drops a buffered chunk
/// when the writer returns `WouldBlock`, `WriteZero`, or another error.
pub struct BoundedRelay {
    limit: usize,
    chunk_size: NonZeroUsize,
    copied: usize,
    pending: PendingWrite,
    exceeded: Option<u8>,
}

impl BoundedRelay {
    /// Create a relay bounded to `limit` bytes using at most `chunk_size` bytes per read.
    #[must_use]
    pub const fn new(limit: usize, chunk_size: NonZeroUsize) -> Self {
        Self {
            limit,
            chunk_size,
            copied: 0,
            pending: PendingWrite::new(Vec::new()),
            exceeded: None,
        }
    }

    /// Total bytes acknowledged by the writer across all relay attempts.
    #[must_use]
    pub const fn copied(&self) -> usize {
        self.copied
    }

    /// Borrow bytes already read from the source but not yet acknowledged by the writer.
    #[must_use]
    pub fn pending(&self) -> &[u8] {
        self.pending.remaining()
    }

    /// Recover the buffered [`PendingWrite`] when abandoning the source reader.
    #[must_use]
    pub fn into_pending(self) -> PendingWrite {
        self.pending
    }

    fn flush_pending(&mut self, writer: &mut impl Write) -> Result<usize, WriteFailure> {
        let before = self.pending.written();
        let outcome = self.pending.write_remaining(writer);
        let delta = self.pending.written().saturating_sub(before);
        self.copied = self.copied.saturating_add(delta);
        match outcome {
            Ok(()) => Ok(delta),
            Err(failure) => Err(failure),
        }
    }

    fn take_reusable_buffer(&mut self, to_read: usize) -> Result<Vec<u8>, RelayError> {
        let mut buffer = std::mem::replace(&mut self.pending, PendingWrite::new(Vec::new()))
            .into_parts()
            .0;
        buffer.clear();
        buffer
            .try_reserve_exact(to_read)
            .map_err(|_| RelayError::Capacity)?;
        buffer.resize(to_read, 0);
        Ok(buffer)
    }

    /// Flush any buffered bytes, then copy up to `limit` bytes until clean EOF.
    ///
    /// At `copied == limit`, reads one probe byte to distinguish clean EOF from
    /// excess input without silently truncating. Once excess input is observed,
    /// subsequent calls continue returning [`RelayError::LimitExceeded`].
    ///
    /// # Errors
    /// Returns read, write, allocation, invalid-count, or limit errors while keeping
    /// any read-but-unwritten bytes buffered for subsequent calls. On
    /// [`RelayError::Write`], `WriteFailure::written` reports the bytes acknowledged
    /// during this `relay` call.
    pub fn relay(
        &mut self,
        reader: &mut impl Read,
        writer: &mut impl Write,
    ) -> Result<usize, RelayError> {
        if let Some(extra) = self.exceeded {
            return Err(RelayError::LimitExceeded {
                limit: self.limit,
                extra,
            });
        }

        let mut written_this_call = 0_usize;
        if !self.pending.is_complete() {
            match self.flush_pending(writer) {
                Ok(delta) => written_this_call = written_this_call.saturating_add(delta),
                Err(failure) => return Err(RelayError::Write(failure)),
            }
        }

        loop {
            if self.copied == self.limit {
                self.pending = PendingWrite::new(Vec::new());
                return self.probe_eof(reader);
            }
            let remaining_budget = self.limit.saturating_sub(self.copied);
            let to_read = remaining_budget.min(self.chunk_size.get());
            let mut buffer = self.take_reusable_buffer(to_read)?;

            let count = loop {
                match reader.read(&mut buffer) {
                    Ok(0) => {
                        self.pending = PendingWrite::new(Vec::new());
                        return Ok(self.copied);
                    }
                    Ok(n) if n <= to_read => break n,
                    Ok(_) => return Err(RelayError::InvalidReadCount),
                    Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
                    Err(cause) => return Err(RelayError::Read(cause)),
                }
            };

            buffer.truncate(count);
            self.pending = PendingWrite::new(buffer);
            match self.flush_pending(writer) {
                Ok(delta) => written_this_call = written_this_call.saturating_add(delta),
                Err(mut failure) => {
                    failure.written = written_this_call.saturating_add(failure.written);
                    return Err(RelayError::Write(failure));
                }
            }
        }
    }

    fn probe_eof(&mut self, reader: &mut impl Read) -> Result<usize, RelayError> {
        let mut probe = [0_u8; 1];
        loop {
            match reader.read(&mut probe) {
                Ok(0) => return Ok(self.copied),
                Ok(1) => {
                    self.exceeded = Some(probe[0]);
                    return Err(RelayError::LimitExceeded {
                        limit: self.limit,
                        extra: probe[0],
                    });
                }
                Ok(_) => return Err(RelayError::InvalidReadCount),
                Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
                Err(cause) => return Err(RelayError::Read(cause)),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct PartialWriter {
        output: Vec<u8>,
        fail_after: Option<usize>,
        error_kind: io::ErrorKind,
    }

    impl PartialWriter {
        fn new(fail_after: Option<usize>, error_kind: io::ErrorKind) -> Self {
            Self {
                output: Vec::new(),
                fail_after,
                error_kind,
            }
        }
    }

    impl Write for PartialWriter {
        fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
            if let Some(limit) = self.fail_after {
                if self.output.len() >= limit {
                    return Err(self.error_kind.into());
                }
                let count = buf.len().min(limit.saturating_sub(self.output.len()));
                self.output.extend_from_slice(&buf[..count]);
                return Ok(count);
            }
            self.output.extend_from_slice(buf);
            Ok(buf.len())
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    struct InterruptedReader<'a> {
        data: &'a [u8],
        pos: usize,
        interrupted_once: bool,
    }

    impl Read for InterruptedReader<'_> {
        fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
            if !self.interrupted_once {
                self.interrupted_once = true;
                return Err(io::ErrorKind::Interrupted.into());
            }
            let remaining = &self.data[self.pos..];
            let count = remaining.len().min(buf.len());
            buf[..count].copy_from_slice(&remaining[..count]);
            self.pos = self.pos.saturating_add(count);
            Ok(count)
        }
    }

    struct OverreportingReader;

    impl Read for OverreportingReader {
        fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
            Ok(buf.len().saturating_add(1))
        }
    }

    #[test]
    fn retains_unwritten_bytes_across_write_failure_and_resumes_once() {
        let mut reader = InterruptedReader {
            data: b"abcdefghij",
            pos: 0,
            interrupted_once: false,
        };
        let mut writer = PartialWriter::new(Some(3), io::ErrorKind::WouldBlock);
        let mut relay = BoundedRelay::new(16, NonZeroUsize::new(6).unwrap());

        let err = relay.relay(&mut reader, &mut writer).unwrap_err();
        assert!(matches!(
            err,
            RelayError::Write(ref failure)
                if failure.written == 3 && failure.cause.kind() == io::ErrorKind::WouldBlock
        ));
        assert_eq!(relay.copied(), 3);
        assert_eq!(relay.pending(), b"def");
        assert_eq!(writer.output, b"abc");

        // Second pause inside the already-buffered chunk retains the remaining suffix.
        writer.fail_after = Some(5);
        let err = relay.relay(&mut reader, &mut writer).unwrap_err();
        assert!(matches!(
            err,
            RelayError::Write(ref failure) if failure.written == 2
        ));
        assert_eq!(relay.copied(), 5);
        assert_eq!(relay.pending(), b"f");
        assert_eq!(writer.output, b"abcde");

        writer.fail_after = None;
        let total = relay.relay(&mut reader, &mut writer).expect("completed");
        assert_eq!(total, 10);
        assert_eq!(relay.copied(), 10);
        assert_eq!(relay.pending(), []);
        assert_eq!(writer.output, b"abcdefghij");
    }

    #[test]
    fn distinguishes_exact_limit_eof_from_excess_input() {
        let mut exact_out = Vec::new();
        let mut exact = BoundedRelay::new(5, NonZeroUsize::new(2).unwrap());
        assert_eq!(exact.relay(&mut &b"12345"[..], &mut exact_out).unwrap(), 5);
        assert_eq!(exact_out, b"12345");
        assert_eq!(exact.into_pending().into_parts(), (Vec::new(), 0));

        let mut excess_out = Vec::new();
        let mut excess = BoundedRelay::new(5, NonZeroUsize::new(2).unwrap());
        let err = excess
            .relay(&mut &b"123456"[..], &mut excess_out)
            .unwrap_err();
        assert!(matches!(
            err,
            RelayError::LimitExceeded {
                limit: 5,
                extra: b'6'
            }
        ));
        assert_eq!(excess.copied(), 5);
        assert_eq!(excess_out, b"12345");
    }

    #[test]
    fn zero_limit_accepts_empty_input_and_preserves_first_excess_byte() {
        let mut empty_out = Vec::new();
        let mut empty_relay = BoundedRelay::new(0, NonZeroUsize::new(4).unwrap());
        assert_eq!(empty_relay.relay(&mut &b""[..], &mut empty_out).unwrap(), 0);

        let mut nonempty_out = Vec::new();
        let mut nonempty_relay = BoundedRelay::new(0, NonZeroUsize::new(4).unwrap());
        let err = nonempty_relay
            .relay(&mut &b"x"[..], &mut nonempty_out)
            .unwrap_err();
        assert!(matches!(
            err,
            RelayError::LimitExceeded {
                limit: 0,
                extra: b'x'
            }
        ));
        assert_eq!(nonempty_out, []);
    }

    #[test]
    fn rejects_reader_reporting_more_bytes_than_buffer() {
        let mut out = Vec::new();
        let mut relay = BoundedRelay::new(8, NonZeroUsize::new(4).unwrap());
        let err = relay.relay(&mut OverreportingReader, &mut out).unwrap_err();
        assert!(matches!(err, RelayError::InvalidReadCount));
        assert_eq!(relay.copied(), 0);
        assert_eq!(out, []);
    }

    #[test]
    fn huge_chunk_size_does_not_allocate_beyond_remaining_limit() {
        let mut out = Vec::new();
        let mut relay = BoundedRelay::new(4, NonZeroUsize::MAX);
        assert_eq!(relay.relay(&mut &b"test"[..], &mut out).unwrap(), 4);
        assert_eq!(out, b"test");
    }

    #[test]
    fn into_pending_preserves_unwritten_chunk_when_abandoning_reader() {
        let mut writer = PartialWriter::new(Some(2), io::ErrorKind::BrokenPipe);
        let mut relay = BoundedRelay::new(10, NonZeroUsize::new(5).unwrap());
        assert!(relay.relay(&mut &b"hello"[..], &mut writer).is_err());

        let pending = relay.into_pending();
        assert_eq!(pending.remaining(), b"llo");
        assert_eq!(pending.written(), 2);
    }

    #[test]
    fn repeated_relay_after_limit_exceeded_remains_an_error() {
        let mut input = &b"123456"[..];
        let mut out = Vec::new();
        let mut relay = BoundedRelay::new(5, NonZeroUsize::new(2).unwrap());

        let first = relay.relay(&mut input, &mut out).unwrap_err();
        assert!(matches!(
            first,
            RelayError::LimitExceeded {
                limit: 5,
                extra: b'6'
            }
        ));
        let second = relay.relay(&mut input, &mut out).unwrap_err();
        assert!(matches!(
            second,
            RelayError::LimitExceeded {
                limit: 5,
                extra: b'6'
            }
        ));
        assert_eq!(out, b"12345");
    }

    #[test]
    fn write_failure_reports_total_bytes_acknowledged_within_single_relay_call() {
        let mut writer = PartialWriter::new(Some(5), io::ErrorKind::WouldBlock);
        let mut relay = BoundedRelay::new(10, NonZeroUsize::new(3).unwrap());
        let err = relay
            .relay(&mut &b"abcdefghij"[..], &mut writer)
            .unwrap_err();
        assert!(matches!(
            err,
            RelayError::Write(ref failure)
                if failure.written == 5 && failure.cause.kind() == io::ErrorKind::WouldBlock
        ));
        assert_eq!(relay.copied(), 5);
        assert_eq!(relay.pending(), b"f");
        assert!(err.to_string().contains("5 bytes"));

        // Resume pending "f" (1 byte) and read/fail mid-way through next chunk (2 bytes).
        writer.fail_after = Some(8);
        let err = relay.relay(&mut &b"ghij"[..], &mut writer).unwrap_err();
        assert!(matches!(
            err,
            RelayError::Write(ref failure)
                if failure.written == 3 && failure.cause.kind() == io::ErrorKind::WouldBlock
        ));
        assert_eq!(relay.copied(), 8);
        assert_eq!(relay.pending(), b"i");
    }

    #[test]
    fn reports_read_capacity_write_zero_and_probe_invalid_count_errors() {
        struct FailingReader;
        impl Read for FailingReader {
            fn read(&mut self, _buf: &mut [u8]) -> io::Result<usize> {
                Err(io::ErrorKind::ConnectionReset.into())
            }
        }
        struct ZeroWriter;
        impl Write for ZeroWriter {
            fn write(&mut self, _buf: &[u8]) -> io::Result<usize> {
                Ok(0)
            }
            fn flush(&mut self) -> io::Result<()> {
                Ok(())
            }
        }

        let mut out = Vec::new();
        let mut relay = BoundedRelay::new(8, NonZeroUsize::new(4).unwrap());
        let read_err = relay.relay(&mut FailingReader, &mut out).unwrap_err();
        assert!(matches!(read_err, RelayError::Read(_)));
        assert!(std::error::Error::source(&read_err).is_some());
        assert!(read_err.to_string().contains("relay read failed"));

        let mut probe_relay = BoundedRelay::new(0, NonZeroUsize::new(4).unwrap());
        let probe_err = probe_relay.relay(&mut FailingReader, &mut out).unwrap_err();
        assert!(matches!(probe_err, RelayError::Read(_)));

        let mut probe_over = BoundedRelay::new(0, NonZeroUsize::new(4).unwrap());
        let over_err = probe_over
            .relay(&mut OverreportingReader, &mut out)
            .unwrap_err();
        assert!(matches!(over_err, RelayError::InvalidReadCount));
        assert!(std::error::Error::source(&over_err).is_none());

        let mut cap_relay = BoundedRelay::new(usize::MAX, NonZeroUsize::MAX);
        let cap_err = cap_relay.relay(&mut &b"x"[..], &mut out).unwrap_err();
        assert!(matches!(cap_err, RelayError::Capacity));
        assert!(cap_err.to_string().contains("allocation failed"));

        let mut zero_relay = BoundedRelay::new(8, NonZeroUsize::new(4).unwrap());
        let zero_err = zero_relay
            .relay(&mut &b"data"[..], &mut ZeroWriter)
            .unwrap_err();
        assert!(matches!(
            zero_err,
            RelayError::Write(ref f) if f.written == 0 && f.cause.kind() == io::ErrorKind::WriteZero
        ));
        assert!(std::error::Error::source(&zero_err).is_some());
        assert_eq!(zero_relay.pending(), b"data");
    }
}
