//! Read one little-endian u32 length-prefixed frame with bounded allocation and explicit partial-frame failures.

use crate::read_exact_or_end::{ReadFailure, ReadStatus, read_exact_or_end};
use std::{
    collections::TryReserveError,
    io::{self, Read},
};

/// Incomplete or invalid frame read.
#[derive(Debug)]
pub enum FrameReadError {
    /// Header read failed before all four bytes arrived.
    Header {
        /// Header buffer; valid bytes are its prefix reported by cause.
        header: [u8; 4],
        /// Header read error and valid prefix length.
        cause: ReadFailure,
    },
    /// Declared length exceeds caller limit or host representation.
    Limit {
        /// Length declared in input header.
        declared: u32,
        /// Maximum configured payload byte count.
        maximum: usize,
    },
    /// Payload buffer allocation failed after reading its valid header.
    Capacity {
        /// Declared length.
        declared: u32,
        /// Allocation failure.
        cause: TryReserveError,
    },
    /// Payload read failed after a valid header.
    Payload {
        /// Original declared length.
        declared: u32,
        /// Successfully read payload prefix.
        prefix: Vec<u8>,
        /// Underlying I/O or synthesized unexpected-EOF error.
        cause: io::Error,
    },
}

/// Read a complete bounded frame or report clean end before its header.
///
/// # Errors
/// Reports invalid lengths, allocation failure and partial header or payload reads with recoverable prefix data.
pub fn read_length_prefixed_frame(
    reader: &mut impl Read,
    max_payload: usize,
) -> Result<Option<Vec<u8>>, FrameReadError> {
    let mut header = [0_u8; 4];
    match read_exact_or_end(reader, &mut header) {
        Ok(ReadStatus::Complete) => {}
        Ok(ReadStatus::End) => return Ok(None),
        Err(cause) => return Err(FrameReadError::Header { header, cause }),
    }
    let declared = u32::from_le_bytes(header);
    let length = usize::try_from(declared)
        .ok()
        .filter(|&length| length <= max_payload)
        .ok_or(FrameReadError::Limit {
            declared,
            maximum: max_payload,
        })?;
    let mut payload = Vec::new();
    payload
        .try_reserve_exact(length)
        .map_err(|cause| FrameReadError::Capacity { declared, cause })?;
    payload.resize(length, 0);
    match read_exact_or_end(reader, &mut payload) {
        Ok(ReadStatus::Complete) => Ok(Some(payload)),
        Ok(ReadStatus::End) => Err(FrameReadError::Payload {
            declared,
            prefix: Vec::new(),
            cause: io::ErrorKind::UnexpectedEof.into(),
        }),
        Err(error) => {
            payload.truncate(error.bytes_read);
            Err(FrameReadError::Payload {
                declared,
                prefix: payload,
                cause: error.cause,
            })
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn distinguishes_empty_frame_from_clean_stream_end() {
        let mut source = &[0, 0, 0, 0][..];
        assert_eq!(
            read_length_prefixed_frame(&mut source, 0).expect("valid frame"),
            Some(vec![])
        );
        assert_eq!(
            read_length_prefixed_frame(&mut source, 0).expect("clean EOF"),
            None
        );
    }

    #[test]
    fn reports_partial_header_and_payload_separately() {
        let error = read_length_prefixed_frame(&mut &[2, 0][..], 2).expect_err("partial header");
        match error {
            FrameReadError::Header { header, cause } => {
                assert_eq!(&header[..cause.bytes_read], &[2, 0]);
                assert_eq!(cause.cause.kind(), io::ErrorKind::UnexpectedEof);
            }
            other => panic!("unexpected: {other:?}"),
        }
        let error = read_length_prefixed_frame(&mut &[3, 0, 0, 0, 9, 8][..], 3)
            .expect_err("partial payload");
        match error {
            FrameReadError::Payload {
                declared,
                prefix,
                cause,
            } => {
                assert_eq!(declared, 3);
                assert_eq!(prefix, [9, 8]);
                assert_eq!(cause.kind(), io::ErrorKind::UnexpectedEof);
            }
            other => panic!("unexpected: {other:?}"),
        }
    }

    #[test]
    fn rejects_excessive_declared_length_before_reading_payload() {
        let mut source = &[255, 255, 255, 255, 7][..];
        assert!(matches!(
            read_length_prefixed_frame(&mut source, 16),
            Err(FrameReadError::Limit {
                declared: u32::MAX,
                maximum: 16
            })
        ));
        assert_eq!(source, &[7]);
    }
}
