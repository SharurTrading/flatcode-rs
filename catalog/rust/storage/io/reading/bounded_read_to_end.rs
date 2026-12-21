//! Read bounded bytes to clean EOF without allocating proportional to the declared maximum.

use std::io::{self, Read};

/// Reason a bounded read stopped before clean EOF.
#[derive(Debug)]
pub enum ReadStop {
    /// The configured limit was reached and one additional byte was observed.
    Limit(u8),
    /// Output allocation failed before the next read.
    Capacity,
    /// Reader returned an I/O error.
    Io(io::Error),
    /// Reader reported an invalid count for the provided destination.
    InvalidCount,
}

/// Bounded read failure preserving accepted bytes.
#[derive(Debug)]
pub struct BoundedReadFailure {
    /// All accepted bytes in original input order.
    pub accepted: Vec<u8>,
    /// Why the read did not complete.
    pub reason: ReadStop,
}

impl std::fmt::Display for BoundedReadFailure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match &self.reason {
            ReadStop::Limit(_) => write!(f, "read exceeded {} byte limit", self.accepted.len()),
            ReadStop::Capacity => f.write_str("read buffer allocation failed"),
            ReadStop::Io(cause) => write!(
                f,
                "read failed after {} bytes: {cause}",
                self.accepted.len()
            ),
            ReadStop::InvalidCount => f.write_str("reader reported an invalid byte count"),
        }
    }
}
impl std::error::Error for BoundedReadFailure {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match &self.reason {
            ReadStop::Io(cause) => Some(cause),
            _ => None,
        }
    }
}

/// Read to clean EOF within the declared byte limit.
///
/// # Errors
/// Returns accepted bytes together with budget, allocation or I/O failure information.
pub fn bounded_read_to_end(
    reader: &mut impl Read,
    limit: usize,
) -> Result<Vec<u8>, BoundedReadFailure> {
    let mut output = Vec::new();
    let mut chunk = [0_u8; 4096];
    loop {
        let remaining = limit.saturating_sub(output.len());
        let capacity = remaining.max(1).min(chunk.len());
        if remaining != 0 && output.try_reserve(capacity).is_err() {
            return Err(BoundedReadFailure {
                accepted: output,
                reason: ReadStop::Capacity,
            });
        }
        match reader.read(&mut chunk[..capacity]) {
            Ok(0) => return Ok(output),
            Ok(count) if count <= capacity => {
                if remaining == 0 {
                    return Err(BoundedReadFailure {
                        accepted: output,
                        reason: ReadStop::Limit(chunk[0]),
                    });
                }
                output.extend_from_slice(&chunk[..count]);
            }
            Ok(_) => {
                return Err(BoundedReadFailure {
                    accepted: output,
                    reason: ReadStop::InvalidCount,
                });
            }
            Err(error) if error.kind() == io::ErrorKind::Interrupted => {}
            Err(error) => {
                return Err(BoundedReadFailure {
                    accepted: output,
                    reason: ReadStop::Io(error),
                });
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn distinguishes_exact_limit_from_excess_byte() {
        assert_eq!(
            bounded_read_to_end(&mut &b"abc"[..], 3).expect("exact"),
            b"abc"
        );
        let mut source = &b"abcde"[..];
        let error = bounded_read_to_end(&mut source, 3).expect_err("too long");
        assert_eq!(error.accepted, b"abc");
        assert!(matches!(error.reason, ReadStop::Limit(b'd')));
        assert_eq!(source, b"e");
    }

    #[test]
    fn does_not_preallocate_huge_declared_maximum() {
        assert_eq!(
            bounded_read_to_end(&mut &b"x"[..], usize::MAX).expect("small"),
            b"x"
        );
    }

    #[test]
    fn supports_zero_budget_with_clean_end_or_excess() {
        assert_eq!(
            bounded_read_to_end(&mut &[][..], 0).expect("empty"),
            Vec::<u8>::new()
        );
        let error = bounded_read_to_end(&mut &b"x"[..], 0).expect_err("excess");
        assert_eq!(error.accepted, Vec::<u8>::new());
        assert!(matches!(error.reason, ReadStop::Limit(b'x')));
    }
}
