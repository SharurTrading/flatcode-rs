//! Read sequence-numbered records out of one journal segment image.

pub use crate::journal_recovery_scan::RecoveryStop;
use crate::journal_recovery_scan::recover_valid_prefix;
use std::num::NonZeroU32;

/// The records one segment read returned.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SegmentRead {
    /// Payloads paired with their sequence numbers, in segment order.
    pub records: Vec<(u64, Vec<u8>)>,
    /// The first sequence not returned: where the next read should resume.
    ///
    /// When the segment ends before `from_sequence`, this is the segment's
    /// end sequence, so a caller walking segments moves on to the next file
    /// rather than skipping sequences it may still hold.
    pub next_sequence: u64,
    /// Why the recovery scan of the whole segment stopped.
    pub stop: RecoveryStop,
}

/// Returns valid segment records at or after `from_sequence`, capped at `max_records`.
///
/// The whole segment is first reduced to its valid frame prefix with the
/// journal recovery scan, so a torn or corrupt tail reports the same
/// [`RecoveryStop`] here as everywhere else and no record past the first bad
/// frame is ever returned. The record at index `i` of the valid prefix has
/// sequence `first_sequence + i`; a `from_sequence` before `first_sequence`
/// behaves as `first_sequence`. A `max_records` of zero returns nothing and
/// reports the resume point unchanged.
#[must_use]
pub fn read_segment_from(
    bytes: &[u8],
    first_sequence: u64,
    from_sequence: u64,
    max_payload: NonZeroU32,
    max_records: usize,
) -> SegmentRead {
    let scan = recover_valid_prefix(bytes, max_payload);
    let total = scan.records.len();
    let start_sequence = from_sequence.max(first_sequence);
    let skip = usize::try_from(start_sequence.saturating_sub(first_sequence)).unwrap_or(usize::MAX);
    let records: Vec<(u64, Vec<u8>)> = scan
        .records
        .into_iter()
        .enumerate()
        .skip(skip)
        .take(max_records)
        .map(|(index, payload)| {
            (
                first_sequence.saturating_add(u64::try_from(index).unwrap_or(u64::MAX)),
                payload,
            )
        })
        .collect();
    let next_index = skip.saturating_add(records.len()).min(total);
    SegmentRead {
        records,
        next_sequence: first_sequence.saturating_add(u64::try_from(next_index).unwrap_or(u64::MAX)),
        stop: scan.stop,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::record_frame::record_frame;

    #[test]
    fn reads_all_records_with_sequences_from_the_first() {
        let bytes = segment(&[b"a", b"bb", b"ccc"]);
        let read = read_segment_from(&bytes, 10, 10, limit(), 100);
        assert_eq!(
            read.records,
            [
                (10, b"a".to_vec()),
                (11, b"bb".to_vec()),
                (12, b"ccc".to_vec())
            ]
        );
        assert_eq!(read.next_sequence, 13);
        assert_eq!(read.stop, RecoveryStop::CleanEnd);
    }

    #[test]
    fn from_sequence_before_the_segment_starts_at_the_first_record() {
        let bytes = segment(&[b"a", b"b"]);
        let read = read_segment_from(&bytes, 10, 4, limit(), 100);
        assert_eq!(read.records, [(10, b"a".to_vec()), (11, b"b".to_vec())]);
        assert_eq!(read.next_sequence, 12);
    }

    #[test]
    fn from_sequence_skips_earlier_records_and_caps_the_page() {
        let bytes = segment(&[b"a", b"b", b"c", b"d"]);
        let read = read_segment_from(&bytes, 10, 11, limit(), 2);
        assert_eq!(read.records, [(11, b"b".to_vec()), (12, b"c".to_vec())]);
        assert_eq!(read.next_sequence, 13);
        let resumed = read_segment_from(&bytes, 10, read.next_sequence, limit(), 2);
        assert_eq!(resumed.records, [(13, b"d".to_vec())]);
        assert_eq!(resumed.next_sequence, 14);
    }

    #[test]
    fn from_sequence_past_the_end_resumes_at_the_segment_end() {
        let bytes = segment(&[b"a", b"b"]);
        let read = read_segment_from(&bytes, 10, 100, limit(), 5);
        assert_eq!(read.records, Vec::<(u64, Vec<u8>)>::new());
        assert_eq!(read.next_sequence, 12);
        let empty = read_segment_from(&bytes, 10, 11, limit(), 0);
        assert_eq!(empty.records, Vec::<(u64, Vec<u8>)>::new());
        assert_eq!(empty.next_sequence, 11);
    }

    #[test]
    fn torn_tail_is_never_returned_and_reports_the_scan_stop() {
        let mut bytes = segment(&[b"a", b"b"]);
        let valid_len = bytes.len();
        bytes.extend_from_slice(&segment(&[b"c"])[..5]);
        let read = read_segment_from(&bytes, 0, 0, limit(), 10);
        assert_eq!(read.records, [(0, b"a".to_vec()), (1, b"b".to_vec())]);
        assert_eq!(read.next_sequence, 2);
        assert_eq!(
            read.stop,
            RecoveryStop::Truncated {
                at_offset: valid_len
            }
        );
        let corrupt = read_segment_from(b"garbage bytes", 7, 7, limit(), 10);
        assert_eq!(corrupt.records, Vec::<(u64, Vec<u8>)>::new());
        assert_eq!(corrupt.next_sequence, 7);
        assert_eq!(corrupt.stop, RecoveryStop::Corrupt { at_offset: 0 });
    }

    #[test]
    fn empty_segment_reads_nothing_at_its_first_sequence() {
        let read = read_segment_from(&[], 42, 42, limit(), 10);
        assert_eq!(read.records, Vec::<(u64, Vec<u8>)>::new());
        assert_eq!(read.next_sequence, 42);
        assert_eq!(read.stop, RecoveryStop::CleanEnd);
    }

    fn limit() -> NonZeroU32 {
        NonZeroU32::new(16).expect("positive payload limit")
    }

    fn segment(payloads: &[&[u8]]) -> Vec<u8> {
        let mut bytes = Vec::new();
        for payload in payloads {
            bytes.extend_from_slice(&record_frame(payload, limit()).expect("encode test payload"));
        }
        bytes
    }
}
