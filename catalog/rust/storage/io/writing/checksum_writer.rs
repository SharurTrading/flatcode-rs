//! Compute a CRC-32 checksum over bytes as they are successfully written.

use std::io::{self, Write};

/// Reflected IEEE CRC-32 polynomial.
const POLYNOMIAL: u32 = 0xEDB8_8320;

/// Builds the byte-at-a-time CRC-32 lookup table at compile time.
const fn build_table() -> [u32; 256] {
    let mut table = [0_u32; 256];
    let mut index = 0_usize;
    let mut byte_value = 0_u32;
    while index < 256 {
        let mut crc = byte_value;
        let mut bit = 0_u8;
        while bit < 8 {
            crc = if crc & 1 == 1 {
                (crc >> 1) ^ POLYNOMIAL
            } else {
                crc >> 1
            };
            bit = bit.saturating_add(1);
        }
        table[index] = crc;
        index = index.saturating_add(1);
        byte_value = byte_value.saturating_add(1);
    }
    table
}

/// Compile-time CRC-32 lookup table.
const TABLE: [u32; 256] = build_table();

/// Writer adapter maintaining a running CRC-32 (IEEE, reflected).
///
/// Only bytes the wrapped writer reports as accepted enter the checksum,
/// so partial and failed writes never skew it.
#[derive(Debug)]
pub struct ChecksumWriter<W> {
    inner: W,
    state: u32,
    bytes_written: u64,
}

impl<W> ChecksumWriter<W> {
    /// Wrap `inner` with the CRC-32 initial state.
    #[must_use]
    pub const fn new(inner: W) -> Self {
        Self {
            inner,
            state: 0xFFFF_FFFF,
            bytes_written: 0,
        }
    }

    /// Return the finalized CRC-32 of all accepted bytes so far.
    #[must_use]
    pub const fn checksum(&self) -> u32 {
        self.state ^ 0xFFFF_FFFF
    }

    /// Return the number of bytes the wrapped writer accepted.
    #[must_use]
    pub const fn bytes_written(&self) -> u64 {
        self.bytes_written
    }

    /// Borrow the wrapped writer.
    #[must_use]
    pub const fn get_ref(&self) -> &W {
        &self.inner
    }

    /// Consume this adapter and recover the wrapped writer.
    #[must_use]
    pub fn into_inner(self) -> W {
        self.inner
    }

    /// Fold accepted bytes into the running CRC state.
    fn update(&mut self, bytes: &[u8]) {
        let mut state = self.state;
        for &byte in bytes {
            let index = usize::from(u8::try_from(state & 0xFF).unwrap_or(0) ^ byte);
            state = TABLE[index] ^ (state >> 8);
        }
        self.state = state;
    }
}

impl<W: Write> Write for ChecksumWriter<W> {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        let count = self.inner.write(buf)?;
        if count > buf.len() {
            return Err(io::ErrorKind::InvalidData.into());
        }
        self.update(&buf[..count]);
        self.bytes_written = self
            .bytes_written
            .saturating_add(u64::try_from(count).unwrap_or(u64::MAX));
        Ok(count)
    }

    fn flush(&mut self) -> io::Result<()> {
        self.inner.flush()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct ShortWriter {
        output: Vec<u8>,
        per_call: usize,
    }

    impl Write for ShortWriter {
        fn write(&mut self, input: &[u8]) -> io::Result<usize> {
            let count = input.len().min(self.per_call);
            self.output.extend_from_slice(&input[..count]);
            Ok(count)
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    struct FailingWriter;

    impl Write for FailingWriter {
        fn write(&mut self, _input: &[u8]) -> io::Result<usize> {
            Err(io::Error::other("planned failure"))
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    #[test]
    fn empty_input_has_zero_checksum() {
        let mut writer = ChecksumWriter::new(Vec::new());
        assert_eq!(writer.checksum(), 0);
        writer.write_all(b"").expect("empty write");
        assert_eq!(writer.checksum(), 0);
        assert_eq!(writer.bytes_written(), 0);
    }

    #[test]
    fn known_vector_digits_match() {
        let mut writer = ChecksumWriter::new(Vec::new());
        writer.write_all(b"123456789").expect("write digits");
        assert_eq!(writer.checksum(), 0xCBF4_3926);
        assert_eq!(writer.bytes_written(), 9);
        assert_eq!(writer.into_inner(), b"123456789");
    }

    #[test]
    fn known_vector_hello_matches() {
        let mut writer = ChecksumWriter::new(Vec::new());
        writer.write_all(b"hello").expect("write hello");
        assert_eq!(writer.checksum(), 0x3610_A686);
        assert_eq!(writer.bytes_written(), 5);
    }

    #[test]
    fn partial_writer_with_write_all_yields_same_checksum() {
        let mut writer = ChecksumWriter::new(ShortWriter {
            output: Vec::new(),
            per_call: 2,
        });
        writer.write_all(b"123456789").expect("write all short");
        assert_eq!(writer.checksum(), 0xCBF4_3926);
        assert_eq!(writer.bytes_written(), 9);
        assert_eq!(writer.get_ref().output, b"123456789");
        assert_eq!(writer.into_inner().output, b"123456789");
    }

    #[test]
    fn failed_write_leaves_checksum_and_count_unchanged() {
        let mut writer = ChecksumWriter::new(FailingWriter);
        assert!(writer.write(b"hello").is_err());
        assert_eq!(writer.checksum(), 0);
        assert_eq!(writer.bytes_written(), 0);
    }

    #[test]
    fn flush_delegates_without_changing_checksum() {
        let mut writer = ChecksumWriter::new(Vec::new());
        writer.write_all(b"hello").expect("write hello");
        let before = writer.checksum();
        writer.flush().expect("flush");
        assert_eq!(writer.checksum(), before);
        assert_eq!(writer.bytes_written(), 5);
    }

    #[test]
    fn checksum_accumulates_across_writes_like_one_write() {
        let mut split = ChecksumWriter::new(Vec::new());
        split.write_all(b"1234").expect("first part");
        split.write_all(b"56789").expect("second part");
        assert_eq!(split.checksum(), 0xCBF4_3926);
    }
}
