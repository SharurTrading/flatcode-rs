//! Rewrite a journal image keeping only the last record per key.

pub use crate::journal_recovery_scan::RecoveryStop;
use crate::journal_recovery_scan::recover_valid_prefix;
use crate::record_frame::record_frame;
use crate::stream_compaction::compact_indexes;
use std::hash::Hash;
use std::io;
use std::num::NonZeroU32;

/// The outcome of compacting one journal image.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CompactedJournal {
    /// Reframed journal bytes holding only the kept payloads, in the
    /// order of their last occurrence in the input.
    pub bytes: Vec<u8>,
    /// How many payloads were kept: one per distinct key.
    pub kept: usize,
    /// How many recovered payloads were dropped as superseded.
    pub dropped: usize,
    /// Why the recovery scan of the input stopped; anything past the
    /// valid prefix is excluded from the output entirely.
    pub stop: RecoveryStop,
}

/// Compact a journal image down to the last payload per key.
///
/// The valid frame prefix is recovered first, so a truncated or corrupt
/// tail is left out and reported through [`CompactedJournal::stop`]
/// rather than compacted. `compact_indexes` then selects the final
/// payload for each `key_of` key, and the survivors are reframed in
/// order with `record_frame` under the same `max_payload`. Because only
/// whole payloads from the valid prefix are reframed, the output is
/// itself a clean journal image at that limit.
///
/// # Errors
/// Propagates the framing failure if a kept payload cannot be encoded
/// (allocation failure; the size was already validated by recovery).
pub fn compact_journal<K: Eq + Hash>(
    bytes: &[u8],
    max_payload: NonZeroU32,
    key_of: impl Fn(&[u8]) -> K,
) -> io::Result<CompactedJournal> {
    let scan = recover_valid_prefix(bytes, max_payload);
    let kept_indexes = compact_indexes(&scan.records, |payload: &Vec<u8>| key_of(payload));
    let mut output = Vec::new();
    for index in &kept_indexes {
        if let Some(payload) = scan.records.get(*index) {
            output.extend_from_slice(&record_frame(payload, max_payload)?);
        }
    }
    Ok(CompactedJournal {
        kept: kept_indexes.len(),
        dropped: scan.records.len().saturating_sub(kept_indexes.len()),
        bytes: output,
        stop: scan.stop,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::journal_recovery_scan::recover_valid_prefix;

    fn limit() -> NonZeroU32 {
        NonZeroU32::new(64).expect("positive payload limit")
    }

    fn journal(payloads: &[&[u8]]) -> Vec<u8> {
        let mut bytes = Vec::new();
        for payload in payloads {
            bytes.extend_from_slice(&record_frame(payload, limit()).expect("encode payload"));
        }
        bytes
    }

    fn first_byte(payload: &[u8]) -> u8 {
        payload.first().copied().unwrap_or(0)
    }

    #[test]
    fn keeps_only_the_last_payload_per_key_in_order() -> io::Result<()> {
        let input = journal(&[b"a1", b"b1", b"a2", b"c1", b"b2"]);
        let result = compact_journal(&input, limit(), first_byte)?;
        assert_eq!(result.kept, 3);
        assert_eq!(result.dropped, 2);
        assert_eq!(result.stop, RecoveryStop::CleanEnd);
        let recovered = recover_valid_prefix(&result.bytes, limit());
        assert_eq!(
            recovered.records,
            [b"a2".to_vec(), b"c1".to_vec(), b"b2".to_vec()]
        );
        assert_eq!(recovered.stop, RecoveryStop::CleanEnd);
        Ok(())
    }

    #[test]
    fn empty_input_compacts_to_an_empty_clean_journal() -> io::Result<()> {
        let result = compact_journal(&[], limit(), first_byte)?;
        assert_eq!(
            result,
            CompactedJournal {
                bytes: Vec::new(),
                kept: 0,
                dropped: 0,
                stop: RecoveryStop::CleanEnd
            }
        );
        Ok(())
    }

    #[test]
    fn distinct_keys_keep_every_record() -> io::Result<()> {
        let input = journal(&[b"x", b"y", b"z"]);
        let result = compact_journal(&input, limit(), first_byte)?;
        assert_eq!(result.kept, 3);
        assert_eq!(result.dropped, 0);
        assert_eq!(result.bytes, input);
        Ok(())
    }

    #[test]
    fn truncated_tail_is_excluded_and_reported() -> io::Result<()> {
        let mut input = journal(&[b"a1", b"a2"]);
        let valid_len = input.len();
        input.extend_from_slice(&journal(&[b"a3"])[..5]);
        let result = compact_journal(&input, limit(), first_byte)?;
        // The torn "a3" never reaches compaction, so "a2" survives.
        assert_eq!(result.kept, 1);
        assert_eq!(result.dropped, 1);
        assert_eq!(
            result.stop,
            RecoveryStop::Truncated {
                at_offset: valid_len
            }
        );
        assert_eq!(
            recover_valid_prefix(&result.bytes, limit()).records,
            [b"a2".to_vec()]
        );
        Ok(())
    }

    #[test]
    fn corrupt_tail_is_excluded_and_reported() -> io::Result<()> {
        let mut input = journal(&[b"k1", b"k2"]);
        let valid_len = input.len();
        input.extend_from_slice(b"XXXXgarbage!!");
        let result = compact_journal(&input, limit(), first_byte)?;
        assert_eq!(result.kept, 1);
        assert_eq!(result.dropped, 1);
        assert_eq!(
            result.stop,
            RecoveryStop::Corrupt {
                at_offset: valid_len
            }
        );
        Ok(())
    }

    #[test]
    fn keys_can_be_derived_from_the_whole_payload() -> io::Result<()> {
        let input = journal(&[b"same", b"other", b"same"]);
        let result = compact_journal(&input, limit(), <[u8]>::to_vec)?;
        assert_eq!(result.kept, 2);
        assert_eq!(result.dropped, 1);
        assert_eq!(
            recover_valid_prefix(&result.bytes, limit()).records,
            [b"other".to_vec(), b"same".to_vec()]
        );
        Ok(())
    }
}
