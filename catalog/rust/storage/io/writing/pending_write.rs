//! Retain an owned output buffer and acknowledged prefix position across partial write failures.

use crate::write_all_counted::{WriteFailure, write_all_counted};
use std::io::Write;

/// Owned bytes with a successfully acknowledged write prefix.
pub struct PendingWrite {
    bytes: Vec<u8>,
    written: usize,
}

impl PendingWrite {
    /// Create pending output before any bytes have been written.
    #[must_use]
    pub const fn new(bytes: Vec<u8>) -> Self {
        Self { bytes, written: 0 }
    }

    /// Borrow the not-yet-acknowledged suffix.
    #[must_use]
    pub fn remaining(&self) -> &[u8] {
        &self.bytes[self.written..]
    }

    /// Return the total acknowledged byte count.
    #[must_use]
    pub const fn written(&self) -> usize {
        self.written
    }

    /// Determine whether every byte has been acknowledged.
    #[must_use]
    pub fn is_complete(&self) -> bool {
        self.written == self.bytes.len()
    }

    /// Attempt to write the entire remaining suffix.
    ///
    /// # Errors
    /// Preserves newly acknowledged prefix progress and reports the writer error for this attempt.
    pub fn write_remaining(&mut self, writer: &mut impl Write) -> Result<(), WriteFailure> {
        match write_all_counted(writer, self.remaining()) {
            Ok(()) => {
                self.written = self.bytes.len();
                Ok(())
            }
            Err(error) => {
                self.written = self.written.saturating_add(error.written);
                Err(error)
            }
        }
    }

    /// Recover the original owned bytes and acknowledged prefix count.
    #[must_use]
    pub fn into_parts(self) -> (Vec<u8>, usize) {
        (self.bytes, self.written)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retry_writes_only_unacknowledged_suffix() {
        use std::io;
        struct Writer {
            output: Vec<u8>,
            pause: bool,
        }
        impl Write for Writer {
            fn write(&mut self, input: &[u8]) -> io::Result<usize> {
                if self.pause && !self.output.is_empty() {
                    return Err(io::ErrorKind::WouldBlock.into());
                }
                let count = if self.pause {
                    input.len().min(2)
                } else {
                    input.len()
                };
                self.output.extend_from_slice(&input[..count]);
                Ok(count)
            }
            fn flush(&mut self) -> io::Result<()> {
                Ok(())
            }
        }
        let mut pending = PendingWrite::new(b"abcdef".to_vec());
        let mut writer = Writer {
            output: Vec::new(),
            pause: true,
        };
        let error = pending.write_remaining(&mut writer).expect_err("paused");
        assert_eq!(error.written, 2);
        assert_eq!(pending.written(), 2);
        assert_eq!(pending.remaining(), b"cdef");
        writer.pause = false;
        pending.write_remaining(&mut writer).expect("resumed");
        assert!(pending.is_complete());
        pending.write_remaining(&mut writer).expect("no work");
        assert_eq!(writer.output, b"abcdef");
    }

    #[test]
    fn recovering_parts_preserves_original_buffer_and_progress() {
        let mut pending = PendingWrite::new(b"abc".to_vec());
        let mut output = [0; 1];
        let mut destination = &mut output[..];
        assert!(pending.write_remaining(&mut destination).is_err());
        assert_eq!(pending.into_parts(), (b"abc".to_vec(), 1));
    }
}
