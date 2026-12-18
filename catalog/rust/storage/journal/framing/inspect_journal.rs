//! Inspection of framed journals without modifying damaged data.

use crate::read_record_frame::read_record_frame;
use std::io::{self, Read, Seek};
use std::num::NonZeroU32;

/// The confirmed prefix of a framed log.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct JournalPrefix {
    /// Absolute byte boundary after the last valid frame.
    pub end: u64,
    /// Number of accepted frames.
    pub records: u64,
}

/// An inspection failure and the confirmed prefix before the failure.
#[derive(Debug)]
pub struct JournalDamage {
    /// Prefix verified before the failure, if the initial offset was known.
    pub prefix: Option<JournalPrefix>,
    /// Framing, offset or I/O error.
    pub error: io::Error,
}

/// Scans frames from the reader's current offset through exact end of file.
/// The caller must ensure stable input and decide separately how to repair damage.
///
/// # Errors
///
/// Returns the verified prefix and failure for malformed frames, read and seek errors.
pub fn inspect_journal(
    reader: &mut (impl Read + Seek),
    max_payload: NonZeroU32,
) -> Result<JournalPrefix, JournalDamage> {
    let end = reader.stream_position().map_err(|error| JournalDamage {
        prefix: None,
        error,
    })?;
    let mut prefix = JournalPrefix { end, records: 0 };
    loop {
        let payload = read_record_frame(reader, max_payload).map_err(|error| JournalDamage {
            prefix: Some(prefix),
            error,
        })?;
        if payload.is_none() {
            return Ok(prefix);
        }
        let end = reader.stream_position().map_err(|error| JournalDamage {
            prefix: Some(prefix),
            error,
        })?;
        let records = prefix.records.checked_add(1).ok_or_else(|| JournalDamage {
            prefix: Some(prefix),
            error: io::Error::other("record count exhausted"),
        })?;
        prefix = JournalPrefix { end, records };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Cursor;

    #[test]
    fn reports_valid_prefix_before_truncated_frame() {
        let limit = NonZeroU32::new(1).expect("positive payload limit");
        let frame = [b'F', b'L', b'0', b'1', 0, 0, 0, 0, 0, 0, 0, 0];
        assert_eq!(
            inspect_journal(&mut Cursor::new([]), limit).expect("empty journal"),
            JournalPrefix { end: 0, records: 0 }
        );
        assert_eq!(
            inspect_journal(&mut Cursor::new(frame), limit).expect("complete frame"),
            JournalPrefix {
                end: 12,
                records: 1
            }
        );
        let mut bytes = frame.to_vec();
        bytes.push(b'F');
        let damage = inspect_journal(&mut Cursor::new(bytes), limit).unwrap_err();
        assert_eq!(
            damage.prefix,
            Some(JournalPrefix {
                end: 12,
                records: 1
            })
        );
        assert_eq!(damage.error.kind(), io::ErrorKind::UnexpectedEof);
    }
}
