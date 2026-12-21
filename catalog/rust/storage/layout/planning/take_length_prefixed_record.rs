//! Read one little-endian 32-bit-length-prefixed payload and retain the remaining input.

/// Read one little-endian 32-bit-length-prefixed payload and retain the remaining input.
///
/// Truncated records or lengths above the caller's ceiling are rejected.
#[must_use]
pub fn take_length_prefixed_record(bytes: &[u8], ceiling: usize) -> Option<(&[u8], &[u8])> {
    let length = u32::from_le_bytes(bytes.get(..4)?.try_into().ok()?);
    let length = usize::try_from(length).ok()?;
    let body = bytes.get(4..)?;
    if length > ceiling || length > body.len() {
        return None;
    }
    Some(body.split_at(length))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn returns_payload_and_unconsumed_suffix() {
        assert_eq!(
            take_length_prefixed_record(&[2, 0, 0, 0, 9, 8, 7], 2),
            Some((&[9, 8][..], &[7][..]))
        );
    }

    #[test]
    fn rejects_short_or_oversized_record() {
        assert_eq!(
            [
                take_length_prefixed_record(&[3, 0, 0, 0, 9], 3),
                take_length_prefixed_record(&[2, 0, 0, 0, 9, 8], 1)
            ],
            [None, None]
        );
    }
}
