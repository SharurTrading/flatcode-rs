//! Recover the valid frame prefix of an in-memory journal image.

use crate::read_record_frame::read_record_frame;
use std::io;
use std::num::NonZeroU32;

/// Why a recovery scan stopped.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RecoveryStop {
    /// The input ended exactly on a frame boundary.
    CleanEnd,
    /// A frame starting at this offset is incomplete: the input ran out mid-frame.
    Truncated {
        /// Offset of the first byte of the incomplete frame.
        at_offset: usize,
    },
    /// A frame starting at this offset is present but invalid (magic, length or checksum).
    Corrupt {
        /// Offset of the first byte of the invalid frame.
        at_offset: usize,
    },
}

/// The valid prefix recovered from a journal image.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RecoveryScan {
    /// Payloads of the valid frames, in journal order.
    pub records: Vec<Vec<u8>>,
    /// Byte count of the valid prefix; bytes from here on were not recovered.
    pub valid_bytes: usize,
    /// Why the scan stopped.
    pub stop: RecoveryStop,
}

/// Walks frames from offset 0 and returns every payload before the first invalid frame.
///
/// The underlying decoder reports only `io::Error`, so the stop reason is classified by kind:
/// `UnexpectedEof` (a partial header or payload) maps to [`RecoveryStop::Truncated`], and
/// every other failure (bad magic, oversized length or checksum mismatch, all
/// `InvalidData`) maps to [`RecoveryStop::Corrupt`]. Empty input is a clean end with no
/// records. The scan never resynchronizes past a bad frame.
#[must_use]
pub fn recover_valid_prefix(input: &[u8], max_payload: NonZeroU32) -> RecoveryScan {
    let mut records = Vec::new();
    let mut rest = input;
    loop {
        let at_offset = input.len().saturating_sub(rest.len());
        match read_record_frame(&mut rest, max_payload) {
            Ok(Some(payload)) => records.push(payload),
            Ok(None) => {
                return RecoveryScan {
                    records,
                    valid_bytes: at_offset,
                    stop: RecoveryStop::CleanEnd,
                };
            }
            Err(error) => {
                let stop = if error.kind() == io::ErrorKind::UnexpectedEof {
                    RecoveryStop::Truncated { at_offset }
                } else {
                    RecoveryStop::Corrupt { at_offset }
                };
                return RecoveryScan {
                    records,
                    valid_bytes: at_offset,
                    stop,
                };
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::record_frame::record_frame;

    fn limit() -> NonZeroU32 {
        NonZeroU32::new(16).expect("positive payload limit")
    }

    fn journal(payloads: &[&[u8]]) -> Vec<u8> {
        let mut bytes = Vec::new();
        for payload in payloads {
            bytes.extend_from_slice(&record_frame(payload, limit()).expect("encode test payload"));
        }
        bytes
    }

    #[test]
    fn empty_input_is_a_clean_end_with_no_records() {
        let scan = recover_valid_prefix(&[], limit());
        assert_eq!(scan.records, Vec::<Vec<u8>>::new());
        assert_eq!(scan.valid_bytes, 0);
        assert_eq!(scan.stop, RecoveryStop::CleanEnd);
    }

    #[test]
    fn all_valid_frames_recover_to_a_clean_end() {
        let bytes = journal(&[b"abc", b"", b"de"]);
        let scan = recover_valid_prefix(&bytes, limit());
        assert_eq!(scan.records, [b"abc".to_vec(), Vec::new(), b"de".to_vec()]);
        assert_eq!(scan.valid_bytes, bytes.len());
        assert_eq!(scan.stop, RecoveryStop::CleanEnd);
    }

    #[test]
    fn torn_tail_reports_truncated_at_frame_offset() {
        let mut bytes = journal(&[b"abc"]);
        let first_len = bytes.len();
        bytes.extend_from_slice(&journal(&[b"de"])[..5]);
        let scan = recover_valid_prefix(&bytes, limit());
        assert_eq!(scan.records, [b"abc".to_vec()]);
        assert_eq!(scan.valid_bytes, first_len);
        assert_eq!(
            scan.stop,
            RecoveryStop::Truncated {
                at_offset: first_len
            }
        );
    }

    #[test]
    fn checksum_mismatch_reports_corrupt_at_frame_offset() {
        let mut bytes = journal(&[b"abc", b"de"]);
        let last = bytes.len().saturating_sub(1);
        bytes[last] = b'X';
        let scan = recover_valid_prefix(&bytes, limit());
        assert_eq!(scan.records, [b"abc".to_vec()]);
        assert_eq!(scan.valid_bytes, 15);
        assert_eq!(scan.stop, RecoveryStop::Corrupt { at_offset: 15 });
    }

    #[test]
    fn garbage_first_frame_recovers_nothing_as_corrupt() {
        let scan = recover_valid_prefix(b"not a journal at all", limit());
        assert_eq!(scan.records, Vec::<Vec<u8>>::new());
        assert_eq!(scan.valid_bytes, 0);
        assert_eq!(scan.stop, RecoveryStop::Corrupt { at_offset: 0 });
    }

    #[test]
    fn oversized_frame_for_limit_is_corrupt_not_truncated() {
        let bytes = journal(&[b"abc"]);
        let small = NonZeroU32::new(2).expect("positive payload limit");
        let scan = recover_valid_prefix(&bytes, small);
        assert_eq!(scan.records, Vec::<Vec<u8>>::new());
        assert_eq!(scan.stop, RecoveryStop::Corrupt { at_offset: 0 });
    }
}
