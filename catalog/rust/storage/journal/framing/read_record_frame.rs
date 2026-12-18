//! Strict streaming decoding of bounded, checksummed records.

use crate::record_checksum::record_checksum;
use std::io::{self, Read};
use std::num::NonZeroU32;

/// Reads one framed payload, or returns `None` at an exact record boundary.
///
/// # Errors
///
/// Reports I/O failures, partial records, bad magic, excessive payload lengths,
/// allocation failure and checksum mismatches. Does not attempt resynchronization.
pub fn read_record_frame(
    reader: &mut impl Read,
    max_payload: NonZeroU32,
) -> io::Result<Option<Vec<u8>>> {
    let mut first = [0];
    loop {
        match reader.read(&mut first) {
            Ok(0) => return Ok(None),
            Ok(_) => break,
            Err(error) if error.kind() == io::ErrorKind::Interrupted => (),
            Err(error) => return Err(error),
        }
    }
    let mut magic_tail = [0; 3];
    reader.read_exact(&mut magic_tail)?;
    if first != *b"F" || magic_tail != *b"L01" {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "bad record magic",
        ));
    }
    let mut length = [0; 4];
    let mut checksum = [0; 4];
    reader.read_exact(&mut length)?;
    reader.read_exact(&mut checksum)?;
    let length = u32::from_le_bytes(length);
    if length > max_payload.get() {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "record exceeds limit",
        ));
    }
    let length = usize::try_from(length)
        .map_err(|error| io::Error::new(io::ErrorKind::InvalidData, error))?;
    let mut payload = Vec::new();
    payload
        .try_reserve_exact(length)
        .map_err(io::Error::other)?;
    payload.resize(length, 0);
    reader.read_exact(&mut payload)?;
    if record_checksum(&payload) != u32::from_le_bytes(checksum) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            "record checksum mismatch",
        ));
    }
    Ok(Some(payload))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_valid_frame_and_rejects_incomplete_corrupt_or_oversize_frames() {
        struct Broken;
        impl Read for Broken {
            fn read(&mut self, _: &mut [u8]) -> io::Result<usize> {
                Err(io::Error::new(
                    io::ErrorKind::UnexpectedEof,
                    "underlying reader failed",
                ))
            }
        }
        let limit = NonZeroU32::new(3).expect("positive payload limit");
        let frame = [
            b'F', b'L', b'0', b'1', 3, 0, 0, 0, 194, 65, 36, 53, b'a', b'b', b'c',
        ];
        assert!(read_record_frame(&mut Broken, limit).is_err());
        let mut input = frame.as_slice();
        assert_eq!(
            read_record_frame(&mut input, limit).expect("read complete frame"),
            Some(b"abc".to_vec())
        );
        assert_eq!(
            read_record_frame(&mut input, limit).expect("clean end of stream"),
            None
        );
        for end in 1..frame.len() {
            assert!(read_record_frame(&mut &frame[..end], limit).is_err());
        }
        let mut corrupt = frame;
        corrupt[14] = b'd';
        assert_eq!(
            read_record_frame(&mut corrupt.as_slice(), limit)
                .unwrap_err()
                .kind(),
            io::ErrorKind::InvalidData
        );
        assert!(
            read_record_frame(
                &mut frame.as_slice(),
                NonZeroU32::new(2).expect("positive payload limit")
            )
            .is_err()
        );
    }
}
