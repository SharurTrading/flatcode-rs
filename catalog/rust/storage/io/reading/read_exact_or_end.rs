//! Read exactly one fixed-width buffer while distinguishing clean end-of-input from a truncated record.

use std::io::{self, Read};

/// Outcome of a complete fixed-width read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReadStatus {
    /// Entire requested buffer was filled.
    Complete,
    /// End of input occurred before any bytes were read.
    End,
}

/// Failure during a fixed-width read.
#[derive(Debug)]
pub struct ReadFailure {
    /// Number of valid bytes written into the destination prefix.
    pub bytes_read: usize,
    /// Underlying I/O error or synthesized unexpected-EOF error.
    pub cause: io::Error,
}

impl std::fmt::Display for ReadFailure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "read failed after {} bytes: {}",
            self.bytes_read, self.cause
        )
    }
}
impl std::error::Error for ReadFailure {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&self.cause)
    }
}

/// Read a complete buffer or clean EOF.
///
/// # Errors
/// Reports partial EOF or I/O failure, preserving successful prefix length.
pub fn read_exact_or_end(
    reader: &mut impl Read,
    buffer: &mut [u8],
) -> Result<ReadStatus, ReadFailure> {
    let mut bytes_read = 0_usize;
    while bytes_read < buffer.len() {
        let remaining = &mut buffer[bytes_read..];
        match reader.read(remaining) {
            Ok(0) if bytes_read == 0 => return Ok(ReadStatus::End),
            Ok(0) => {
                return Err(ReadFailure {
                    bytes_read,
                    cause: io::ErrorKind::UnexpectedEof.into(),
                });
            }
            Ok(count) if count <= remaining.len() => {
                bytes_read = bytes_read.checked_add(count).ok_or_else(|| ReadFailure {
                    bytes_read,
                    cause: io::ErrorKind::InvalidData.into(),
                })?;
            }
            Ok(_) => {
                return Err(ReadFailure {
                    bytes_read,
                    cause: io::ErrorKind::InvalidData.into(),
                });
            }
            Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
            Err(cause) => return Err(ReadFailure { bytes_read, cause }),
        }
    }
    Ok(ReadStatus::Complete)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn distinguishes_clean_end_from_partial_end() {
        let mut buffer = [0; 3];
        assert_eq!(
            read_exact_or_end(&mut &[][..], &mut buffer).expect("end"),
            ReadStatus::End
        );
        let error = read_exact_or_end(&mut &b"ab"[..], &mut buffer).expect_err("partial");
        assert_eq!(error.bytes_read, 2);
        assert_eq!(error.cause.kind(), io::ErrorKind::UnexpectedEof);
        assert!(std::error::Error::source(&error).is_some());
        assert_eq!(&buffer[..2], b"ab");
    }

    #[test]
    fn fills_destination_across_short_and_interrupted_reads() {
        struct ChunkReader {
            interrupted: bool,
            source: io::Cursor<Vec<u8>>,
        }
        impl Read for ChunkReader {
            fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
                if !self.interrupted {
                    self.interrupted = true;
                    return Err(io::ErrorKind::Interrupted.into());
                }
                let count = buffer.len().min(1);
                self.source.read(&mut buffer[..count])
            }
        }
        let mut reader = ChunkReader {
            interrupted: false,
            source: io::Cursor::new(b"abc".to_vec()),
        };
        let mut buffer = [0; 3];
        assert_eq!(
            read_exact_or_end(&mut reader, &mut buffer).expect("full"),
            ReadStatus::Complete
        );
        assert_eq!(&buffer, b"abc");
    }
}
