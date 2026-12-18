//! Binary encoding for one ordered, nonempty transaction.

use crate::mutation::Mutation;
use std::io;
use std::num::NonZeroU32;

/// A decoded transaction with a positive revision and nonempty changes.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CommitRecord {
    revision: u64,
    mutations: Vec<Mutation>,
}

impl CommitRecord {
    /// Returns the transaction revision.
    #[must_use]
    pub const fn revision(&self) -> u64 {
        self.revision
    }

    /// Returns the ordered changes.
    #[must_use]
    pub fn mutations(&self) -> &[Mutation] {
        &self.mutations
    }

    /// Consumes the record, yielding its revision and changes.
    #[must_use]
    pub fn into_parts(self) -> (u64, Vec<Mutation>) {
        (self.revision, self.mutations)
    }
}

fn invalid_input() -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, "invalid or oversized commit")
}

fn invalid_data() -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, "malformed commit")
}

fn append(output: &mut Vec<u8>, bytes: &[u8], limit: usize) -> io::Result<()> {
    if output
        .len()
        .checked_add(bytes.len())
        .is_none_or(|total| total > limit)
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

/// Encodes revision and ordered changes within a maximum payload size.
///
/// # Errors
///
/// Returns invalid input for zero revision, empty changes or size overflow.
pub fn encode_commit(
    revision: u64,
    mutations: &[Mutation],
    max_payload: NonZeroU32,
) -> io::Result<Vec<u8>> {
    if revision == 0 || mutations.is_empty() {
        return Err(invalid_input());
    }
    let max = usize::try_from(max_payload.get()).map_err(|_| invalid_input())?;
    let mut output = Vec::new();
    append(&mut output, &revision.to_le_bytes(), max)?;
    for mutation in mutations {
        match mutation {
            Mutation::Put { key, value } => {
                append(&mut output, &[1], max)?;
                append_field(&mut output, key, max)?;
                append_field(&mut output, value, max)?;
            }
            Mutation::Delete { key } => {
                append(&mut output, &[0], max)?;
                append_field(&mut output, key, max)?;
            }
        }
    }
    Ok(output)
}

fn take<'a>(input: &mut &'a [u8], length: usize) -> io::Result<&'a [u8]> {
    let (field, tail) = input.split_at_checked(length).ok_or_else(invalid_data)?;
    *input = tail;
    Ok(field)
}

fn take_field(input: &mut &[u8]) -> io::Result<Vec<u8>> {
    let raw = take(input, 4)?.try_into().map_err(|_| invalid_data())?;
    let length = usize::try_from(u32::from_le_bytes(raw)).map_err(|_| invalid_data())?;
    Ok(take(input, length)?.to_vec())
}

/// Decodes a complete transaction payload. Every byte must belong to a change.
///
/// # Errors
///
/// Rejects empty changes, zero revision, truncated fields and unknown operation tags.
pub fn decode_commit(mut payload: &[u8]) -> io::Result<CommitRecord> {
    let revision = u64::from_le_bytes(
        take(&mut payload, 8)?
            .try_into()
            .map_err(|_| invalid_data())?,
    );
    if revision == 0 || payload.is_empty() {
        return Err(invalid_data());
    }
    let mut mutations = Vec::new();
    while !payload.is_empty() {
        let tag = take(&mut payload, 1)?[0];
        let key = take_field(&mut payload)?;
        let mutation = match tag {
            0 => Mutation::Delete { key },
            1 => Mutation::Put {
                key,
                value: take_field(&mut payload)?,
            },
            _ => return Err(invalid_data()),
        };
        mutations.push(mutation);
    }
    Ok(CommitRecord {
        revision,
        mutations,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mutations() -> Vec<Mutation> {
        vec![
            Mutation::Put {
                key: vec![0],
                value: vec![1, 2],
            },
            Mutation::Delete { key: vec![] },
        ]
    }

    #[test]
    fn round_trips_put_and_delete_mutations() {
        let mutations = mutations();
        let limit = NonZeroU32::new(25).expect("positive payload limit");
        let payload = encode_commit(1, &mutations, limit).expect("encode valid commit");
        assert_eq!(
            decode_commit(&payload)
                .expect("decode valid commit")
                .into_parts(),
            (1, mutations.clone())
        );
    }

    #[test]
    fn encoding_rejects_zero_revision_empty_batch_and_oversize_payload() {
        let mutations = mutations();
        let limit = NonZeroU32::new(25).expect("positive payload limit");
        assert!(encode_commit(0, &mutations, limit).is_err());
        assert!(encode_commit(1, &[], limit).is_err());
        assert!(
            encode_commit(
                1,
                &mutations,
                NonZeroU32::new(24).expect("positive payload limit")
            )
            .is_err()
        );
    }

    #[test]
    fn decoding_rejects_truncated_payload_and_unknown_mutation_kind() {
        let mutations = mutations();
        let limit = NonZeroU32::new(25).expect("positive payload limit");
        let payload = encode_commit(1, &mutations, limit).expect("valid commit");
        assert!(decode_commit(&payload[..9]).is_err());
        assert!(decode_commit(&payload[..24]).is_err());
        let mut unknown_kind = payload;
        unknown_kind[8] = 7;
        assert!(decode_commit(&unknown_kind).is_err());
    }
}
