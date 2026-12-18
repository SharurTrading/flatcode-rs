//! Versioned, checksummed, bounded binary record framing.

use crate::record_checksum::record_checksum;
use std::io;
use std::num::NonZeroU32;

/// Encodes magic, little-endian length, checksum and payload.
///
/// # Errors
///
/// Returns an error for oversized payloads, addressable size overflow or allocation failure.
pub fn record_frame(payload: &[u8], max_payload: NonZeroU32) -> io::Result<Vec<u8>> {
    let length = u32::try_from(payload.len())
        .ok()
        .filter(|length| *length <= max_payload.get())
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "record exceeds limit"))?;
    let capacity = payload.len().checked_add(12).ok_or_else(|| {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            "frame exceeds addressable size",
        )
    })?;
    let mut frame = Vec::new();
    frame
        .try_reserve_exact(capacity)
        .map_err(io::Error::other)?;
    frame.extend_from_slice(b"FL01");
    frame.extend_from_slice(&length.to_le_bytes());
    frame.extend_from_slice(&record_checksum(payload).to_le_bytes());
    frame.extend_from_slice(payload);
    Ok(frame)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_header_checksum_and_payload() {
        let limit = NonZeroU32::new(3).expect("positive payload limit");
        assert_eq!(
            record_frame(b"abc", limit).expect("encode three-byte payload"),
            [
                b'F', b'L', b'0', b'1', 3, 0, 0, 0, 194, 65, 36, 53, b'a', b'b', b'c'
            ]
        );
        assert_eq!(
            record_frame(b"", limit)
                .expect("encode empty payload")
                .len(),
            12
        );
    }

    #[test]
    fn rejects_payload_exceeding_limit() {
        let limit = NonZeroU32::new(3).expect("positive payload limit");
        assert_eq!(
            record_frame(b"abcd", limit).unwrap_err().kind(),
            io::ErrorKind::InvalidInput
        );
    }
}
