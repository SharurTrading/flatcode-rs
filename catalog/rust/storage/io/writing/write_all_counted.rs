//! Write all supplied bytes or return the exact successfully written prefix length with the I/O error.

use std::io::{self, Write};

/// I/O failure after a known written prefix.
#[derive(Debug)]
pub struct WriteFailure {
    /// Number of bytes acknowledged by successful writes.
    pub written: usize,
    /// Underlying error or synthesized write-zero / invalid-count error.
    pub cause: io::Error,
}

impl std::fmt::Display for WriteFailure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "write failed after {} bytes: {}",
            self.written, self.cause
        )
    }
}
impl std::error::Error for WriteFailure {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&self.cause)
    }
}

/// Write the entire input without discarding partial-progress information.
///
/// # Errors
/// Returns the successful prefix byte count and cause of incomplete writing.
pub fn write_all_counted(writer: &mut impl Write, bytes: &[u8]) -> Result<(), WriteFailure> {
    let mut written = 0_usize;
    while written < bytes.len() {
        let remaining = &bytes[written..];
        match writer.write(remaining) {
            Ok(0) => {
                return Err(WriteFailure {
                    written,
                    cause: io::ErrorKind::WriteZero.into(),
                });
            }
            Ok(count) if count <= remaining.len() => {
                written = written.checked_add(count).ok_or_else(|| WriteFailure {
                    written,
                    cause: io::ErrorKind::InvalidData.into(),
                })?;
            }
            Ok(_) => {
                return Err(WriteFailure {
                    written,
                    cause: io::ErrorKind::InvalidData.into(),
                });
            }
            Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
            Err(cause) => return Err(WriteFailure { written, cause }),
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn retries_interruption_and_short_writes() {
        struct Writer {
            first: bool,
            data: Vec<u8>,
        }
        impl Write for Writer {
            fn write(&mut self, buffer: &[u8]) -> io::Result<usize> {
                if self.first {
                    self.first = false;
                    return Err(io::ErrorKind::Interrupted.into());
                }
                let count = buffer.len().min(1);
                self.data.extend_from_slice(&buffer[..count]);
                Ok(count)
            }
            fn flush(&mut self) -> io::Result<()> {
                Ok(())
            }
        }
        let mut writer = Writer {
            first: true,
            data: Vec::new(),
        };
        write_all_counted(&mut writer, b"abc").expect("complete");
        assert_eq!(writer.data, b"abc");
    }

    #[test]
    fn reports_written_prefix_when_writer_stops() {
        struct Writer {
            written: usize,
        }
        impl Write for Writer {
            fn write(&mut self, buffer: &[u8]) -> io::Result<usize> {
                if self.written == 0 {
                    self.written = buffer.len().min(2);
                    Ok(self.written)
                } else {
                    Err(io::ErrorKind::BrokenPipe.into())
                }
            }
            fn flush(&mut self) -> io::Result<()> {
                Ok(())
            }
        }
        let error = write_all_counted(&mut Writer { written: 0 }, b"abcde").expect_err("failure");
        assert_eq!(error.written, 2);
        assert_eq!(error.cause.kind(), io::ErrorKind::BrokenPipe);
        assert!(std::error::Error::source(&error).is_some());
    }

    #[test]
    fn treats_zero_write_as_failure() {
        let mut destination = &mut [][..];
        let error = write_all_counted(&mut destination, b"x").expect_err("no room");
        assert_eq!(error.written, 0);
        assert_eq!(error.cause.kind(), io::ErrorKind::WriteZero);
    }
}
