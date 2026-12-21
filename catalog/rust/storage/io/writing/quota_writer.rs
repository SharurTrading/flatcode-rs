//! Adapt a writer to an exact logical byte quota while accounting for actual successful writes.

use std::{
    fmt,
    io::{self, Write},
};

/// A nonempty write was attempted after exhausting the byte quota.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ByteQuotaExhausted;

impl fmt::Display for ByteQuotaExhausted {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("byte quota exhausted")
    }
}
impl std::error::Error for ByteQuotaExhausted {}

/// Writer adapter with an exact successful-byte budget.
pub struct QuotaWriter<W> {
    writer: W,
    limit: usize,
    written: usize,
}

impl<W> QuotaWriter<W> {
    /// Wrap a destination without reserving or writing any bytes.
    #[must_use]
    pub const fn new(writer: W, limit: usize) -> Self {
        Self {
            writer,
            limit,
            written: 0,
        }
    }

    /// Return byte count acknowledged by the destination.
    #[must_use]
    pub const fn written(&self) -> usize {
        self.written
    }

    /// Return remaining allowed bytes.
    #[must_use]
    pub const fn remaining(&self) -> usize {
        self.limit.saturating_sub(self.written)
    }

    /// Consume this adapter and recover the destination.
    #[must_use]
    pub fn into_inner(self) -> W {
        self.writer
    }
}

impl<W: Write> Write for QuotaWriter<W> {
    fn write(&mut self, buffer: &[u8]) -> io::Result<usize> {
        if buffer.is_empty() {
            return Ok(0);
        }
        let allowed = buffer.len().min(self.remaining());
        if allowed == 0 {
            return Err(io::Error::other(ByteQuotaExhausted));
        }
        let count = self.writer.write(&buffer[..allowed])?;
        if count > allowed {
            return Err(io::ErrorKind::InvalidData.into());
        }
        self.written = self.written.saturating_add(count);
        Ok(count)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.writer.flush()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn limits_actual_successful_writes_and_reports_exhaustion() {
        let mut writer = QuotaWriter::new(Vec::new(), 3);
        assert_eq!(writer.write(b"abcde").expect("prefix"), 3);
        assert_eq!(writer.written(), 3);
        assert_eq!(writer.remaining(), 0);
        let error = writer.write(b"d").expect_err("quota");
        assert!(
            error
                .get_ref()
                .and_then(|source| source.downcast_ref::<ByteQuotaExhausted>())
                .is_some()
        );
        assert_eq!(writer.write(b"").expect("empty"), 0);
        assert_eq!(writer.into_inner(), b"abc");
    }

    #[test]
    fn underlying_short_write_charges_only_acknowledged_bytes() {
        struct Short(Vec<u8>);
        impl Write for Short {
            fn write(&mut self, input: &[u8]) -> io::Result<usize> {
                let count = input.len().min(1);
                self.0.extend_from_slice(&input[..count]);
                Ok(count)
            }
            fn flush(&mut self) -> io::Result<()> {
                Ok(())
            }
        }
        let mut writer = QuotaWriter::new(Short(Vec::new()), 4);
        assert_eq!(writer.write(b"abc").expect("short"), 1);
        assert_eq!(writer.remaining(), 3);
        writer.write_all(b"bcd").expect("complete");
        assert_eq!(writer.into_inner().0, b"abcd");
    }
}
