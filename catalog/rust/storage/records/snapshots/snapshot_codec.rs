//! Binary serialization of sorted byte-record snapshots.

use std::collections::BTreeMap;
use std::io;
use std::num::NonZeroU32;

/// A complete snapshot at a caller-defined revision.
#[derive(Debug, Eq, PartialEq)]
pub struct RecordSnapshot {
    /// Revision of the materialized records.
    pub revision: u64,
    /// All current records.
    pub records: BTreeMap<Vec<u8>, Vec<u8>>,
}

fn invalid_input() -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, "snapshot exceeds size limit")
}

fn invalid_data() -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, "malformed snapshot")
}

fn append(output: &mut Vec<u8>, bytes: &[u8], limit: usize) -> io::Result<()> {
    if output
        .len()
        .checked_add(bytes.len())
        .is_none_or(|length| length > limit)
    {
        return Err(invalid_input());
    }
    output.extend_from_slice(bytes);
    Ok(())
}

fn append_field(output: &mut Vec<u8>, field: &[u8], limit: usize) -> io::Result<()> {
    let length = u32::try_from(field.len()).map_err(|_| invalid_input())?;
    append(output, &length.to_le_bytes(), limit)?;
    append(output, field, limit)
}

/// Encodes a snapshot as revision and sorted length-prefixed key-value pairs.
///
/// # Errors
///
/// Reports fields or total encoding exceeding configured size limits.
pub fn encode_snapshot(snapshot: &RecordSnapshot, max_payload: NonZeroU32) -> io::Result<Vec<u8>> {
    let limit = usize::try_from(max_payload.get()).map_err(|_| invalid_input())?;
    let mut payload = Vec::new();
    append(&mut payload, &snapshot.revision.to_le_bytes(), limit)?;
    for (key, value) in &snapshot.records {
        append_field(&mut payload, key, limit)?;
        append_field(&mut payload, value, limit)?;
    }
    Ok(payload)
}

fn take<'a>(input: &mut &'a [u8], length: usize) -> io::Result<&'a [u8]> {
    let (field, tail) = input.split_at_checked(length).ok_or_else(invalid_data)?;
    *input = tail;
    Ok(field)
}

fn take_field(input: &mut &[u8]) -> io::Result<Vec<u8>> {
    let length = u32::from_le_bytes(take(input, 4)?.try_into().map_err(|_| invalid_data())?);
    let length = usize::try_from(length).map_err(|_| invalid_data())?;
    Ok(take(input, length)?.to_vec())
}

/// Decodes a complete snapshot payload with strictly ordered, unique keys.
///
/// # Errors
///
/// Rejects incomplete fields and nonascending keys.
pub fn decode_snapshot(mut payload: &[u8]) -> io::Result<RecordSnapshot> {
    let revision = u64::from_le_bytes(
        take(&mut payload, 8)?
            .try_into()
            .map_err(|_| invalid_data())?,
    );
    let mut records = BTreeMap::new();
    while !payload.is_empty() {
        let key = take_field(&mut payload)?;
        let value = take_field(&mut payload)?;
        if records
            .last_key_value()
            .is_some_and(|(previous, _)| previous >= &key)
        {
            return Err(invalid_data());
        }
        records.insert(key, value);
    }
    Ok(RecordSnapshot { revision, records })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_snapshots_and_rejects_oversize_truncated_or_duplicate_records() {
        let limit = NonZeroU32::new(64).expect("positive payload limit");
        let initial = RecordSnapshot {
            revision: 0,
            records: BTreeMap::new(),
        };
        assert_eq!(
            decode_snapshot(&encode_snapshot(&initial, limit).expect("encode empty snapshot"))
                .expect("decode empty snapshot"),
            initial
        );
        let snapshot = RecordSnapshot {
            revision: 7,
            records: BTreeMap::from([(vec![], vec![1]), (vec![2], vec![])]),
        };
        let bytes = encode_snapshot(&snapshot, limit).expect("encode populated snapshot");
        assert_eq!(
            decode_snapshot(&bytes).expect("decode populated snapshot"),
            snapshot
        );
        assert!(
            encode_snapshot(
                &snapshot,
                NonZeroU32::new(9).expect("positive payload limit")
            )
            .is_err()
        );
        assert!(decode_snapshot(&bytes[..bytes.len().saturating_sub(1)]).is_err());
        let mut duplicate_records = bytes[..17].to_vec();
        duplicate_records.extend_from_slice(&bytes[8..17]);
        assert!(decode_snapshot(&duplicate_records).is_err());
    }
}
